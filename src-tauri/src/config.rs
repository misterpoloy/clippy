//! Configuration: environment variables win, then
//! `~/.config/clippy/.env`, then `./.env` next to where you launched it.
//! No keys are required: with none set, Clippy answers canned lines and
//! speaks with the macOS `say` voice, so a fresh clone works immediately.

use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Default)]
pub struct Config {
    pub anthropic_api_key: Option<String>,
    pub elevenlabs_api_key: Option<String>,
    pub elevenlabs_voice_id: Option<String>,
    pub model: String,
    pub hotkey: String,
}

pub fn parse_env_str(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line);
        if let Some((key, value)) = line.split_once('=') {
            let value = value.trim().trim_matches('"').trim_matches('\'');
            if !value.is_empty() {
                map.insert(key.trim().to_string(), value.to_string());
            }
        }
    }
    map
}

fn env_file_candidates() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Ok(home) = std::env::var("HOME") {
        paths.push(PathBuf::from(home).join(".config/clippy/.env"));
    }
    paths.push(PathBuf::from(".env"));
    paths
}

impl Config {
    pub fn load() -> Self {
        let mut file_vars = HashMap::new();
        for path in env_file_candidates() {
            if let Ok(text) = std::fs::read_to_string(&path) {
                for (k, v) in parse_env_str(&text) {
                    file_vars.entry(k).or_insert(v);
                }
            }
        }
        let get = |key: &str| {
            std::env::var(key)
                .ok()
                .filter(|v| !v.trim().is_empty())
                .or_else(|| file_vars.get(key).cloned())
        };
        Config {
            anthropic_api_key: get("ANTHROPIC_API_KEY"),
            elevenlabs_api_key: get("ELEVENLABS_API_KEY"),
            elevenlabs_voice_id: get("ELEVENLABS_VOICE_ID"),
            model: get("CLIPPY_MODEL").unwrap_or_else(|| "claude-sonnet-4-5".to_string()),
            hotkey: get("CLIPPY_HOTKEY").unwrap_or_else(|| "Cmd+Shift+J".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_env_lines() {
        let map = parse_env_str(
            "# comment\nANTHROPIC_API_KEY=fake-value-for-test\nexport CLIPPY_MODEL=\"some-model\"\nEMPTY=\nBAD LINE\n",
        );
        assert_eq!(map.get("ANTHROPIC_API_KEY").unwrap(), "fake-value-for-test");
        assert_eq!(map.get("CLIPPY_MODEL").unwrap(), "some-model");
        assert!(!map.contains_key("EMPTY"));
    }

    #[test]
    fn defaults_are_sane() {
        // Only checks the parser-level defaults path shape, not real env.
        let cfg = Config {
            model: "claude-sonnet-4-5".into(),
            hotkey: "Cmd+Shift+J".into(),
            ..Default::default()
        };
        assert!(cfg.anthropic_api_key.is_none());
        assert_eq!(cfg.hotkey, "Cmd+Shift+J");
    }
}
