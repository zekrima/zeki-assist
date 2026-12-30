# Zeki - AI Personal Assistant (Rust Source Code)

Source code reconstruction of the `zekrima.exe` application found on Desktop.

## Overview

Zeki is a Rust-written Windows desktop application that functions as an AI personal assistant with the following features:

- **Voice input/output** - Microphone capture, Speech-to-Text, Text-to-Speech
- **Dynamic Island integration** - Windows overlay with pill/sidebar UI
- **Live translation (Cicada mode)** - Real-time meeting transcription and translation
- **Quick chat** - Hotkey-triggered AI responses (Alt+Space, Ctrl+Shift+Z)
- **Multiple LLM providers** - Gemini, OpenAI, OpenRouter, Groq
- **Configuration system** - API keys, system prompts, settings persistence

## Source Code Structure

```
zekrima-source/
├── Cargo.toml          # Project configuration with dependencies
├── src/
│   ├── main.rs         # Entry point, AppState, config, tray setup
│   ├── tray.rs         # System tray menu and event handling
│   ├── lib.rs          # Module re-exports
│   └── services/
│       ├── mod.rs      # Service module declarations
│       ├── audio_viz.rs # Audio capture and visualization
│       └── cicada.rs   # Live translation service
```

## Building

Requires Rust and Cargo. Install from: https://rust-lang.org

```bash
cd zekrima-source
cargo build --release
```

## Running

```bash
cargo run
```

The application will start with a tray icon in the system notification area. Configure API keys in the Config menu or via `%APPDATA%\zekrima\config.toml`.

## Features Implementation Status

| Feature | Status |
|---------|--------|
| Tray icon menu | ✅ Complete |
| Config loading/saving | ✅ Complete |
| Voice capture (cpal) | ⚠️ Placeholder |
| STT (Whisper/Gemini) | ⚠️ Placeholder |
| LLM queries (OpenAI/Gemini) | ⚠️ Placeholder |
| TTS synthesis | ⚠️ Placeholder |
| Live translation (Cicada) | ⚠️ Placeholder |
| Hotkey handling | ⚠️ Placeholder |

## Dependencies (Cargo.toml)

Key crates:
- `serde` + `serde_json` - Configuration serialization
- `reqwest` - HTTP client for LLM APIs
- `cpal` - Audio input/output
- `tray-icon` - System tray menu
- `rusqlite` - Local configuration database (optional)
- `chrono` - Timestamp handling

## Customization

- Edit `src/main.rs` to change default system prompt
- Modify `src/services/cicada.rs` for different STT/TTS providers
- Add new LLM provider support in `query_llm()` function
- Adjust tray menu in `tray.rs`

## Notes

This is a source code reconstruction based on reverse-engineering the compiled `zekrima.exe` binary. The original application was written in Rust and uses various crates for the features listed above. Placeholder implementations are included for features that require external API integration or platform-specific code.

For the complete original application experience, you would need to:
1. Obtain API keys from your preferred LLM providers
2. Configure them in the application
3. Run on Windows with appropriate hardware (microphone, etc.)