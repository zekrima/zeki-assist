use std::process;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tray_icon::TrayIcon;
use tray_icon::Menu::{About, Exit, Menu as TrayMenu, Separator};
use tray_icon::Icon;
use serde::Deserialize;
use std::path::PathBuf;
use chrono::Local;

// Application configuration
#[derive(Deserialize, Debug)]
struct Config {
    openai_api_key: Option<String>,
    openrouter_api_key: Option<String>,
    gemini_api_key: Option<String>,
    groq_api_key: Option<String>,
    system_prompt: String,
    language: String,
    hotkey_toggle: String,
    hotkey_chat: String,
    transparency: f32,
    show_dynamic_island: bool,
    auto_hide_island: bool,
    pill_opacity: f32,
    main_opacity: f32,
    island_x: i32,
    island_y: i32,
    enable_voice_input: bool,
    enable_voice_reply: bool,
    llm_provider: String,
    model: String,
}

// State management
struct AppState {
    running: AtomicBool,
    config: Mutex<Config>,
    is_listening: AtomicBool,
    is_translating: AtomicBool,
    message_history: Mutex<Vec<String>>,
}

impl AppState {
    fn new() -> Self {
        AppState {
            running: AtomicBool::new(true),
            config: Mutex::new(Self::load_config()),
            is_listening: AtomicBool::new(false),
            is_translating: AtomicBool::new(false),
            message_history: Mutex::new(Vec::new()),
        }
    }

    fn load_config() -> Config {
        // Try to load config from APPDATA
        let config_path = std::env::var("APPDATA")
            .map(|p| PathBuf::from(p).join("zekrima").join("config.toml"))
            .unwrap_or_else(|_| PathBuf::from("config.toml"));

        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)
                .unwrap_or_else(|_| String::new());
            serde_toml::from_str(&content).unwrap_or_default()
        } else {
            Config::default()
        }
    }

    fn save_config(&self) {
        if let Some(parent) = std::env::var("APPDATA").ok().and_then(|p| {
            std::fs::create_dir_all(format!("{}/zekrima", p), std::io::Error::last().kind())
        }) {
            let _ = std::fs::write(
                format!("{}/config.toml", std::env::var("APPDATA").unwrap()),
                toml::to_string(&*self.config.lock().unwrap()).unwrap_or_default(),
            );
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            openai_api_key: None,
            openrouter_api_key: None,
            gemini_api_key: None,
            groq_api_key: None,
            system_prompt: "Kamu adalah Zeki, asisten AI personal yang ramah, ringkas, dan cerdas di dalam Dynamic Island Windows. Jawab singkat (maksimal 2-4 kalimat kecuali diminta detail), jelas, dan langsung pada intinya.".to_string(),
            language: "id".to_string(),
            hotkey_toggle: "Alt+Space".to_string(),
            hotkey_chat: "Ctrl+Shift+Z".to_string(),
            transparency: 50.0,
            show_dynamic_island: true,
            auto_hide_island: true,
            pill_opacity: 0.8,
            main_opacity: 1.0,
            island_x: 0,
            island_y: 0,
            enable_voice_input: true,
            enable_voice_reply: true,
            llm_provider: "gemini".to_string(),
            model: "gemini-3.8-flash".to_string(),
        }
    }
}

// Menu items enum
enum MainMenuItem {
    Config,
    Separator,
    Exit,
}

// Create the tray menu
fn create_tray_menu(state: AppState) -> tray_icon::Menu {
    tray_icon::Menu::new()
        .add_item(&format!("Zeki v0.1.0"), tray_icon::MenuId::new(0)).set_enabled(false)
        .add_item("Config", tray_icon::MenuId::new(1))
        .add_item("Open Config Folder", tray_icon::MenuId::new(2))
        .add_item(&tray_icon::Menu::new().add_item("OpenRouter", tray_icon::MenuId::new(3)).add_item("Gemini", tray_icon::MenuId::new(4)).add_item("OpenAI", tray_icon::MenuId::new(5)))
        .add_separator()
        .add_item("Auto-Hide Island", state.config.lock().unwrap().show_dynamic_island.then_some("true").unwrap_or("false"), tray_icon::MenuId::new(6))
        .add_toggle("Transparansi Pill", state.config.lock().unwrap().pill_opacity, tray_icon::MenuId::new(7))
        .add_toggle("Transparansi Menu Utama", state.config.lock().unwrap().main_opacity, tray_icon::MenuId::new(8))
        .add_separator()
        .add_item("Quit", tray_icon::MenuId::new(9))
}

// Handle tray menu events
fn handle_tray_event(state: &AppState, event: tray_icon::MenuEvent) {
    match event.id.as_ref() {
        "Quit" => {
            state.running.store(false, Ordering::SeqCst);
            state.save_config();
            process::exit(0);
        }
        "Auto-Hide Island" => {
            let mut config = state.config.lock().unwrap();
            config.show_dynamic_island = !config.show_dynamic_island;
            // Update UI
        }
        "Transparansi Pill" => {
            let mut config = state.config.lock().unwrap();
            // Toggle transparency
        }
        "Transparansi Menu Utama" => {
            let mut config = state.config.lock().unwrap();
            // Toggle main transparency
        }
        _ => {}
    }
}

// Initialize tray icon
fn setup_tray(state: &AppState) -> anyhow::Result<()> {
    let icon = Icon::from_path("assets/icon.png").unwrap_or_else(|| {
        Icon::from_rgb(
            0xFF,
            0xFF,
            0xFF,
            256,
            256,
        )
    });

    let mut menu = create_tray_menu(state.clone());
    menu.add_click_handler(|id| {
        handle_tray_event(state, id);
    });

    let tooltip = "Zeki AI Assistant";
    let mut tray = TrayIcon::new(icon, tooltip, menu)?;
    tray.set_tooltip(tooltip)?;
    Ok(())
}

// Handle hotkeys (simplified)
fn register_hotkeys() -> anyhow::Result<()> {
    // In a real implementation, use a hotkey library like `hotkey` or `winapi`
    // This is a placeholder for Alt+Space, Ctrl+Shift+Z, etc.
    Ok(())
}

// Audio capture using rodio or similar
fn start_microphone_capture(state: &AppState) -> anyhow::Result<()> {
    // Use cpal or rodio for microphone input
    // This is a placeholder
    println!("Starting microphone capture...");
    Ok(())
}

// Voice STT (Speech-to-Text)
fn transcribe_audio(audio_data: &[u8]) -> anyhow::Result<String> {
    // Use Whisper or Gemini STT
    // Placeholder: return text
    Ok("Transcribed text placeholder".to_string())
}

// Voice TTS (Text-to-Speech)
fn synthesize_speech(text: &str) -> anyhow::Result<Vec<u8>> {
    // Use TTS engine (gTTS, eSpeak, or Gemini TTS)
    // Placeholder: return empty bytes
    Ok(vec![])
}

// OpenAI/Gemini/OpenRouter LLM call
fn query_llm(messages: &[(&str, &str)]) -> anyhow::Result<String> {
    let config = state.config.lock().unwrap();
    let api_key = match config.llm_provider.as_str() {
        "openai" => &config.openai_api_key,
        "openrouter" => &config.openrouter_api_key,
        "gemini" | _ => &config.gemini_api_key,
    };

    if api_key.as_ref().map_or(true, |k| k.is_empty()) {
        anyhow::bail!("API key not configured for {}", config.llm_provider);
    }

    // Build request based on provider
    let mut request = reqwest::blocking::Client::new();
    
    // This is a simplified example - real implementation would need proper API formatting
    let response = match config.llm_provider.as_str() {
        "openai" => request.post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", api_key.unwrap()))
            .json(&serde_json::json!({
                "model": config.model,
                "messages": messages,
                "temperature": 0.7
            })),
        "openrouter" => request.post("https://openrouter.ai/api/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", api_key.unwrap()))
            .json(&serde_json::json!({
                "model": config.model,
                "messages": messages
            })),
        "gemini" => request.post("https://generativelanguage.googleapis.com/v1beta/models:generateContent")
            .query(&[("key", api_key.unwrap())])
            .json(&serde_json::json!({
                "contents": messages.iter().map(|(m, _)| serde_json::json!({"role": "user", "parts": [{"text": _}])}).collect::<Vec<_>>())
            })),
        _ => anyhow::bail!("Unsupported LLM provider: {}", config.llm_provider),
    };

    let response_text = response?.text()?;
    // Parse response and extract the assistant message
    Ok(response_text)
}

// Main application entry point
fn main() -> anyhow::Result<()> {
    println!("Starting Zeki AI Assistant...");

    let state = AppState::new();
    
    // Load configuration
    state.save_config();

    // Register hotkeys
    register_hotkeys()?;

    // Setup tray icon
    setup_tray(&state)?;

    // Main event loop
    state.running.store(true, Ordering::SeqCst);
    println!("Zeki is running. Press Alt+Space to toggle, Ctrl+Shift+Z for quick chat.");

    // Simple event loop - in a real app, this would use glutin, winit, or windows event handling
    while state.running.load(Ordering::SeqCst) {
        // Process events
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    Ok(())
}