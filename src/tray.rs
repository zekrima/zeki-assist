use std::sync::atomic::{AtomicBool, Ordering};
use tray_icon::TrayIcon;
use tray_icon::Menu::{About, Exit, Menu as TrayMenu, Separator};
use tray_icon::Icon;
use crossbeam_channel::{bounded, Sender};
use serde::Deserialize;
use chrono::Local;

// Tray state
struct TrayState {
    running: AtomicBool,
    sender: Option<Sender<TrayEvent>>,
    is_listening: AtomicBool,
    is_translating: AtomicBool,
}

#[derive(Clone)]
enum TrayEvent {
    ToggleListen,
    ToggleTranslate,
    QuickChat,
    OpenConfig,
    Quit,
}

impl TrayState {
    fn new() -> anyhow::Result<Self> {
        Ok(TrayState {
            running: AtomicBool::new(true),
            sender: None,
            is_listening: AtomicBool::new(false),
            is_translating: AtomicBool::new(false),
        })
    }

    fn start_listening(&self) {
        self.is_listening.store(true, Ordering::SeqCst);
        // Visual indication - pill shows "Listening..."
    }

    fn stop_listening(&self) {
        self.is_listening.store(false, Ordering::SeqCst);
    }

    fn start_translating(&self) {
        self.is_translating.store(true, Ordering::SeqCst);
    }

    fn stop_translating(&self) {
        self.is_translating.store(false, Ordering::SeqCst);
    }
}

// Create the system tray menu
fn create_tray_menu(state: &TrayState) -> TrayMenu {
    let mut menu = TrayMenu::new();

    // Status item
    let listen_text = if state.is_listening.load(Ordering::SeqCst) {
        "Listening... (Hold to talk)"
    } else {
        "Click to talk"
    };
    menu.add_item(listen_text, tray_icon::MenuId::new(0)).set_enabled(false);

    // Quick chat item
    menu.add_item("Quick Chat (Ctrl+Shift+Z)", tray_icon::MenuId::new(1));

    // Separator
    menu.add_separator();

    // LLM provider submenu
    let mut provider_menu = TrayMenu::new();
    provider_menu.add_item("OpenRouter", tray_icon::MenuId::new(2));
    provider_menu.add_item("Gemini", tray_icon::MenuId::new(3));
    provider_menu.add_item("OpenAI", tray_icon::MenuId::new(4));
    provider_menu.add_item("Groq", tray_icon::MenuId::new(5));
    menu.add_submenu("LLM Provider", provider_menu);

    // Separator
    menu.add_separator();

    // Translation mode
    let translate_text = if state.is_translating.load(Ordering::SeqCst) {
        "Stop Translation"
    } else {
        "Cicada Mode (Live Translator)"
    };
    menu.add_item(translate_text, tray_icon::MenuId::new(6));

    // Separator
    menu.add_separator();

    // Config option
    menu.add_item("Config...", tray_icon::MenuId::new(7));

    // Separator
    menu.add_separator();

    // Exit
    menu.add_item("Exit", tray_icon::MenuId::new(8));

    menu
}

// Update tray icon tooltip and menu
fn update_tray_tooltip(state: &TrayState, tray: &mut TrayIcon) {
    let status = if state.is_listening.load(Ordering::SeqCst) {
        "Zeki - Listening"
    } else if state.is_translating.load(Ordering::SeqCst) {
        "Zeki - Live Translation"
    } else {
        "Zeki AI Assistant"
    };
    tray.set_tooltip(status)?;
}

// Handle tray menu events
fn handle_menu_event(state: &TrayState, event: tray_icon::MenuEvent) -> anyhow::Result<bool> {
    match event.id.as_ref() {
        "Exit" => {
            state.running.store(false, Ordering::SeqCst);
            return Ok(true);
        }
        "Toggle Listen" | "Click to talk" => {
            if state.is_listening.load(Ordering::SeqCst) {
                state.stop_listening();
            } else {
                state.start_listening();
            }
            Ok(false)
        }
        "Quick Chat" => {
            // Trigger quick chat mode
            Ok(false)
        }
        "Cicada Mode (Live Translator)" | "Stop Translation" => {
            if state.is_translating.load(Ordering::SeqCst) {
                state.stop_translating();
            } else {
                state.start_translating();
            }
            Ok(false)
        }
        "OpenRouter" | "Gemini" | "OpenAI" | "Groq" => {
            // Switch LLM provider
            Ok(false)
        }
        "Config..." => {
            // Open configuration window
            Ok(false)
        }
        _ => Ok(false),
    }
}

// Initialize the tray icon with menu
fn setup_tray() -> anyhow::Result<TrayIcon> {
    // Create default icon
    let icon = Icon::from_path("assets/icon.png").unwrap_or_else(|| {
        // Create a simple white icon
        let mut buf = vec![0u8; 256 * 256 * 4]; // RGBA
        // Simple Z-like pattern
        for i in (0..256*256).step_by(4) {
            buf[i] = 255; // R
            buf[i+1] = 105; // G (Zeki)
            buf[i+2] = 235; // B
            buf[i+3] = 255; // A
        }
        Icon::from_rgba(buf, 256, 256).unwrap()
    });

    let state = TrayState::new()?;
    
    // Create initial menu
    let mut menu = create_tray_menu(&state);
    
    // Set up click handler
    menu.add_click_handler(|id| {
        let _ = handle_menu_event(&state, id);
    });

    let tooltip = "Zeki AI Assistant";
    let mut tray = TrayIcon::new(icon, tooltip, menu)?;
    tray.set_tooltip(tooltip)?;

    Ok(tray)
}

// Main tray event loop
fn run_tray_event_loop(tray: &mut TrayIcon, state: &TrayState) {
    // In a real implementation, this would handle OS events
    // For now, just keep the tray alive
    std::thread::sleep(std::time::Duration::from_secs(3600));
}