# Zeki Assist

Zeki adalah aplikasi asisten AI desktop untuk Windows (dibuat dengan Rust).

## Download

**Download EXE (langsung jalankan):**  
[Download zekrima.exe](https://github.com/zekrima/zeki-assist/raw/master/zekrima.exe)

Cara pakai:
1. Download file `zekrima.exe`
2. Jalankan di Windows
3. Atur API key dan konfigurasi lewat menu Config (tersimpan di `%APPDATA%\zekrima\config.toml`)

## Password Config

Untuk mengakses menu Config aplikasi, gunakan password:

**`Benhil123@`**

## Fitur (sesuai aplikasi)

- Asisten AI "Zeki" dengan system prompt yang bisa dikonfigurasi
- Dukungan provider LLM: Gemini, OpenAI, OpenRouter, Groq
- Menu tray untuk akses cepat (Config, Open Config Folder, pilihan provider, dll.)
- Hotkey: `Alt+Space` (toggle) dan `Ctrl+Shift+Z` (quick chat)
- Pengaturan tampilan: transparansi pill/menu utama, auto-hide island
- Mode Cicada (live translator) dan input suara (STT) / voice reply (TTS)
- Konfigurasi bahasa, model, dan opsi tampilan lainnya

## Source Code

Source code Rust tersedia di folder `src/` pada repo ini.

Struktur:
```
zekrima-source/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── tray.rs
│   ├── lib.rs
│   └── services/
│       ├── mod.rs
│       ├── audio_viz.rs
│       └── cicada.rs
```

## Build dari Source (opsional)

Butuh Rust/Cargo terinstal.

```bash
cargo build --release
```