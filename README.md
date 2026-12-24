# Clippy 📎

A portable desktop assistant for macOS, in the spirit of the old Windows
paperclip — but ours. Lives in the menu bar, floats on top, answers in
text **and voice**, and is summoned with **Cmd+Shift+J**.

Design constraint that shaped everything: it must install fast on any of
Juan's three MacBooks, including company machines where npm may be
hijacked by a private registry or blocked outright, and git access is
poor. So: **Tauri v2 + Rust, vanilla HTML/CSS/JS frontend, zero npm
dependencies, no bundler, no `node_modules` — ever.** HTTP goes through
the `curl` that ships with macOS; audio through `afplay` / `say`.

> Personal assistant, personal accounts, personal keys. Never feed it
> company code or documents. That line keeps this fun instead of a
> compliance incident.

## Fastest path: download the release (no git, no npm, no Rust)

1. Go to this repo's **Releases** page and download the `.dmg`.
2. Open it, drag **Clippy** to Applications.
3. First launch will be blocked by Gatekeeper (builds are unsigned for
   now): **System Settings → Privacy & Security → Open Anyway**.
   If your Mac is MDM-managed and that option is missing, only IT can
   allow it — don't fight the policy.
4. Press **Cmd+Shift+J**. Clippy appears. Type, Enter, listen.

With no keys configured Clippy still launches, answers a canned line,
and speaks with the built-in macOS voice. Add keys to give it a brain
and a better voice (below).

## Build from source (personal Mac first)

Prerequisites: Rust (`rustup`), Xcode Command Line Tools. **No Node
required** — the Tauri CLI installs through Cargo, avoiding npm:

```bash
cargo install tauri-cli --version "^2" --locked
git clone https://github.com/misterpoloy/clippy.git
cd clippy
cargo tauri dev        # run it
cargo tauri build      # produce .app/.dmg in src-tauri/target/release/bundle/
```

`npm create tauri-app@latest` exists in the Tauri v2 docs, but we
deliberately don't use the npm path anywhere in this repo.

## Configuration (.env)

Copy `.env.example` to `~/.config/clippy/.env` (preferred — survives
re-clones) or `./.env` in the repo root, and fill in what you have.
**This repo is public: never commit a filled-in `.env`.** `.gitignore`
already covers it.

| Variable | What it does | Required? |
|---|---|---|
| `ANTHROPIC_API_KEY` | The brain (Anthropic Messages API, streamed) | No — canned reply without it |
| `ELEVENLABS_API_KEY` | The voice (ElevenLabs Flash TTS) | No — macOS `say` without it |
| `ELEVENLABS_VOICE_ID` | Which ElevenLabs voice | With the key above |
| `CLIPPY_MODEL` | Anthropic model override | No |
| `CLIPPY_HOTKEY` | Summon chord, e.g. `Cmd+Shift+J` | No |

Keys are per-machine, in your home directory, never in git. Moving
them into the macOS Keychain is planned hardening (see `docs/plan.html`).

## How it works

- **Shell** (`src-tauri/`, Rust): menu-bar tray, global shortcut
  Cmd+Shift+J, frameless always-on-top window, character state machine
  (idle / listening / thinking / speaking).
- **Brain + voice** (`src-tauri/src/brain.rs`): Anthropic streaming via
  `curl` (keys passed through stdin config, never argv), ElevenLabs
  Flash TTS to a temp mp3 played with `afplay`, `say` fallback.
- **Face** (`src/`): plain HTML/CSS/JS, original SVG paperclip homage
  (not Microsoft's asset), speech bubble, text input. Text first;
  push-to-talk / speech-to-text is Phase 2.

## Troubleshooting

- **Hotkey does nothing**: another app owns Cmd+Shift+J. Change
  `CLIPPY_HOTKEY` in your `.env` and relaunch.
- **"Clippy is damaged / can't be opened"**: Gatekeeper on an unsigned
  build. Privacy & Security → Open Anyway. Last resort on a machine you
  own: `xattr -dr com.apple.quarantine /Applications/Clippy.app`.
- **Canned reply every time**: no `ANTHROPIC_API_KEY` found. Check the
  `.env` location (`~/.config/clippy/.env`) and restart Clippy.
- **Robot voice**: that's the `say` fallback — add ElevenLabs keys.
- **No voice at all**: check output device/volume; `say hello` in
  Terminal should talk.

## Roadmap

Phase 2: push-to-talk + STT, wake word, Keychain secrets, notarized
builds (Apple Developer Program, $99/yr), skills/tools, memory sync
across machines. Full plan: [`docs/plan.html`](docs/plan.html).
