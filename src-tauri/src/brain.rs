//! Brain + voice, in Rust, with zero extra crates.
//!
//! HTTP goes through `/usr/bin/curl`, which ships with every Mac, so a
//! company npm registry (or a blocked one) is irrelevant. API keys are
//! passed to curl via its stdin config (`-K -`), never as argv, so they
//! do not show up in `ps`. Audio plays through `afplay`; without an
//! ElevenLabs key we fall back to the built-in macOS `say` voice.
//! Without an Anthropic key we answer with a canned line, so a fresh
//! clone on any Mac does something on first launch.

use crate::config::Config;
use crate::state::ClippyState;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use tauri::{AppHandle, Emitter};

const SYSTEM_PROMPT: &str = "You are Clippy, a small, cheerful desktop assistant living on \
Juan's Mac. Answer briefly and warmly, in the language Juan used. Two or three sentences \
unless he asks for more. You are a personal assistant: never ask for or repeat company \
confidential information.";

fn set_state(app: &AppHandle, state: ClippyState) {
    let _ = app.emit("clippy://state", state.as_str());
}

fn emit_token(app: &AppHandle, token: &str) {
    let _ = app.emit("clippy://token", token.to_string());
}

/// Spawn curl with headers supplied through stdin config, body via a
/// temp file. Returns the child so callers can stream stdout.
fn curl_with_headers(headers: &[String], args: &[&str], body: Option<&str>) -> Option<Child> {
    let mut cmd = Command::new("/usr/bin/curl");
    cmd.args(["-sS", "-K", "-"]).args(args);
    let mut body_path = None;
    if let Some(body) = body {
        let path = std::env::temp_dir().join(format!("clippy-body-{}.json", std::process::id()));
        std::fs::write(&path, body).ok()?;
        cmd.arg("--data-binary").arg(format!("@{}", path.display()));
        body_path = Some(path);
    }
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = cmd.spawn().ok()?;
    if let Some(mut stdin) = child.stdin.take() {
        for header in headers {
            let _ = writeln!(stdin, "header = \"{}\"", header.replace('"', "\\\""));
        }
    }
    if let Some(path) = body_path {
        let _ = std::fs::remove_file(path);
    }
    Some(child)
}

/// Stream an Anthropic Messages reply token by token. Returns full text.
fn anthropic_stream(app: &AppHandle, cfg: &Config, prompt: &str) -> Option<String> {
    let key = cfg.anthropic_api_key.as_ref()?;
    let body = serde_json::json!({
        "model": cfg.model,
        "max_tokens": 1024,
        "stream": true,
        "system": SYSTEM_PROMPT,
        "messages": [{"role": "user", "content": prompt}]
    })
    .to_string();
    let headers = vec![
        format!("x-api-key: {key}"),
        "anthropic-version: 2023-06-01".to_string(),
        "content-type: application/json".to_string(),
    ];
    let mut child = curl_with_headers(
        &headers,
        &["-N", "https://api.anthropic.com/v1/messages"],
        Some(&body),
    )?;
    let stdout = child.stdout.take()?;
    let mut full = String::new();
    for line in BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        let Some(data) = line.strip_prefix("data:") else {
            continue;
        };
        let Ok(event) = serde_json::from_str::<serde_json::Value>(data.trim()) else {
            continue;
        };
        if event["type"] == "content_block_delta" {
            if let Some(text) = event["delta"]["text"].as_str() {
                full.push_str(text);
                emit_token(app, text);
            }
        }
    }
    let _ = child.wait();
    if full.trim().is_empty() {
        None
    } else {
        Some(full)
    }
}

fn speak_elevenlabs(cfg: &Config, text: &str) -> bool {
    let (Some(key), Some(voice)) = (&cfg.elevenlabs_api_key, &cfg.elevenlabs_voice_id) else {
        return false;
    };
    let body = serde_json::json!({
        "text": text,
        "model_id": "eleven_flash_v2_5"
    })
    .to_string();
    let url = format!(
        "https://api.elevenlabs.io/v1/text-to-speech/{voice}/stream?output_format=mp3_44100_128"
    );
    let out = std::env::temp_dir().join(format!("clippy-voice-{}.mp3", std::process::id()));
    let headers = vec![
        format!("xi-api-key: {key}"),
        "content-type: application/json".to_string(),
    ];
    let Some(mut child) = curl_with_headers(
        &headers,
        &[&url, "-o", &out.to_string_lossy()],
        Some(&body),
    ) else {
        return false;
    };
    let ok = child.wait().map(|s| s.success()).unwrap_or(false)
        && std::fs::metadata(&out).map(|m| m.len() > 1024).unwrap_or(false);
    if ok {
        let _ = Command::new("/usr/bin/afplay").arg(&out).status();
    }
    let _ = std::fs::remove_file(&out);
    ok
}

fn speak_say(text: &str) {
    let _ = Command::new("/usr/bin/say").arg(text).status();
}

pub fn run_turn(app: AppHandle, prompt: String) {
    let cfg = Config::load();
    set_state(&app, ClippyState::Thinking);
    let _ = app.emit("clippy://reset", ());

    let reply = anthropic_stream(&app, &cfg, &prompt).unwrap_or_else(|| {
        let canned = if cfg.anthropic_api_key.is_none() {
            "Hi, I'm Clippy. I don't have a brain key yet — copy .env.example to \
             ~/.config/clippy/.env and add ANTHROPIC_API_KEY, then ask me again."
                .to_string()
        } else {
            "Hmm, I couldn't reach my brain just now. Check the network and try again."
                .to_string()
        };
        emit_token(&app, &canned);
        canned
    });

    set_state(&app, ClippyState::Speaking);
    if !speak_elevenlabs(&cfg, &reply) {
        speak_say(&reply);
    }
    set_state(&app, ClippyState::Idle);
    let _ = app.emit("clippy://done", ());
}
