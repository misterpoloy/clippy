pub mod brain;
pub mod config;
pub mod state;

use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager,
};
use tauri_plugin_global_shortcut::{
    Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
};

fn toggle_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

/// Parse e.g. "Cmd+Shift+J" / "Ctrl+Alt+P". Falls back to Cmd+Shift+J.
fn parse_hotkey(spec: &str) -> Shortcut {
    let mut modifiers = Modifiers::empty();
    let mut code = Code::KeyJ;
    for part in spec.split('+') {
        match part.trim().to_ascii_lowercase().as_str() {
            "cmd" | "command" | "super" | "meta" => modifiers |= Modifiers::SUPER,
            "shift" => modifiers |= Modifiers::SHIFT,
            "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
            "alt" | "option" => modifiers |= Modifiers::ALT,
            "a" => code = Code::KeyA,
            "b" => code = Code::KeyB,
            "c" => code = Code::KeyC,
            "d" => code = Code::KeyD,
            "e" => code = Code::KeyE,
            "f" => code = Code::KeyF,
            "g" => code = Code::KeyG,
            "h" => code = Code::KeyH,
            "i" => code = Code::KeyI,
            "j" => code = Code::KeyJ,
            "k" => code = Code::KeyK,
            "l" => code = Code::KeyL,
            "m" => code = Code::KeyM,
            "n" => code = Code::KeyN,
            "o" => code = Code::KeyO,
            "p" => code = Code::KeyP,
            "q" => code = Code::KeyQ,
            "r" => code = Code::KeyR,
            "s" => code = Code::KeyS,
            "t" => code = Code::KeyT,
            "u" => code = Code::KeyU,
            "v" => code = Code::KeyV,
            "w" => code = Code::KeyW,
            "x" => code = Code::KeyX,
            "y" => code = Code::KeyY,
            "z" => code = Code::KeyZ,
            _ => {}
        }
    }
    if modifiers.is_empty() {
        modifiers = Modifiers::SUPER | Modifiers::SHIFT;
    }
    Shortcut::new(Some(modifiers), code)
}

#[tauri::command]
fn ask(app: AppHandle, prompt: String) {
    std::thread::spawn(move || brain::run_turn(app, prompt));
}

#[tauri::command]
fn hide_window(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![ask, hide_window])
        .setup(|app| {
            // Menu-bar presence: show/hide + quit, no Dock icon needed.
            let toggle = MenuItem::with_id(app, "toggle", "Show / Hide Clippy", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit Clippy", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle, &quit])?;
            let _tray = TrayIconBuilder::new()
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "toggle" => toggle_window(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            // Global summon: Cmd+Shift+J by default (CLIPPY_HOTKEY).
            let cfg = config::Config::load();
            let shortcut = parse_hotkey(&cfg.hotkey);
            app.global_shortcut()
                .on_shortcut(shortcut, |app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle_window(app);
                    }
                })?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Clippy");
}

#[cfg(test)]
mod tests {
    #[test]
    fn hotkey_parses() {
        // Construction must not panic for the documented specs.
        let _ = super::parse_hotkey("Cmd+Shift+J");
        let _ = super::parse_hotkey("Ctrl+Alt+P");
        let _ = super::parse_hotkey("garbage");
    }
}
