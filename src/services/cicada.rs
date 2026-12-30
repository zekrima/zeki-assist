use std::sync::atomic::{AtomicBool, Ordering};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use chrono::Local;

// Cicada translation service for live meeting transcription
struct CicadaService {
    is_active: AtomicBool,
    target_lang: String,
    reply_lang: String,
    show_original: bool,
    client: Client,
    api_key: String,
}

#[derive(Debug, Clone)]
enum CicadaMode {
    ListenOnly,      // Just transcribe
    Translate,       // Translate to target language
    TranslateReply,  // Translate and generate reply
    Summary,         // Generate summary
}

#[derive(Deserialize, Serialize, Debug)]
struct TranscriptionResult {
    text: String,
    start: f64,
    end: f64,
    speaker: Option<String>,
}

#[derive(Debug, Clone)]
struct TranslationPair {
    original: String,
    translated: String,
}

impl CicadaService {
    fn new(api_key: String, target_lang: String, reply_lang: String) -> anyhow::Result<Self> {
        Ok(CicadaService {
            is_active: AtomicBool::new(false),
            target_lang,
            reply_lang,
            show_original: false,
            client: Client::new(),
            api_key,
        })
    }

    fn start(&self) {
        self.is_active.store(true, Ordering::SeqCst);
    }

    fn stop(&self) {
        self.is_active.store(false, Ordering::SeqCst);
    }

    fn is_running(&self) -> bool {
        self.is_active.load(Ordering::SeqCst)
    }

    /// Analyze audio and produce transcription
    fn transcribe(&self, audio_chunk: &[u8]) -> anyhow::Result<Option<TranscriptionResult>> {
        // In a real implementation, send audio to STT service
        // Options: Groq Whisper (free), OpenAI Whisper, Gemini Audio
        
        // Placeholder - would need to encode audio properly
        if audio_chunk.is_empty() {
            return Ok(None);
        }
        
        // For now, return a mock result
        Ok(Some(TranscriptionResult {
            text: "Audio transcribed placeholder".to_string(),
            start: Local::now().timestamp() as f64,
            end: (Local::now().timestamp() + 5) as f64,
            speaker: None,
        }))
    }

    /// Translate text to target language
    fn translate_text(&self, text: &str) -> anyhow::Result<String> {
        // Use the configured LLM to translate
        let prompt = format!(
            "Translate this text to {}: {}\nProvide only the translation, no commentary:",
            self.target_lang, text
        );
        
        // Would call LLM here
        Ok(text.to_string()) // Placeholder
    }

    /// Generate a concise reply in the target language
    fn generate_reply(&self, context: &str) -> anyhow::Result<String> {
        let prompt = format!(
            "Based on the following context, provide a short, natural response (2-3 sentences max) in {}:\n\n{}",
            self.reply_lang, context
        );
        
        // Would call LLM here
        Ok("Response placeholder".to_string())
    }

    /// Process a chunk of audio: transcribe, optionally translate, and optionally generate reply
    fn process_audio(&self, audio_chunk: &[u8]) -> anyhow::Result<Option<TranslationPair>> {
        // Step 1: Transcribe
        let transcription = self.transcribe(audio_chunk)?;
        
        let Some(text) = transcription else {
            return Ok(None);
        };
        
        // Step 2: Translate if target language is set and different from original
        let translated = if !self.target_lang.is_empty() && self.target_lang != "id" {
            Some(self.translate_text(&text)?)
        } else {
            Some(text.clone())
        };
        
        // Step 3: Generate reply if in reply mode
        let reply = if self.is_active.load(Ordering::SeqCst) {
            Some(self.generate_reply(&text)?)
        } else {
            None
        };
        
        Ok(Some(TranslationPair {
            original: text,
            translated: translated.unwrap_or_default(),
        }))
    }
}

// Default implementation
impl Default for CicadaService {
    fn new() -> Self {
        // Read API key from config
        let api_key = std::env::var("GEMINI_API_KEY")
            .unwrap_or_else(|_| std::env::var("OPENAI_API_KEY").unwrap_or_default());
        
        Self::new(api_key, "id".to_string(), "en".to_string()).unwrap()
    }
}

// Cicada configuration struct
#[derive(Deserialize, Debug)]
struct CicadaConfig {
    target_lang: String,
    reply_lang: String,
    stt_provider: String,
    tts_voice: String,
    tts_enabled: bool,
    glossary: String,
    auto__reply: bool,
    quick_reply_prompt: String,
}

impl Default for CicadaConfig {
    fn default() -> Self {
        CicadaConfig {
            target_lang: "id".to_string(),
            reply_lang: "en".to_string(),
            stt_provider: "groq".to_string(),
            tts_voice: "gemini-3.8-flash-tts".to_string(),
            tts_enabled: true,
            glossary: "".to_string(),
            auto__reply: false,
            quick_reply_prompt: "Lanjut, teruskan balasan atau poin berikutnya secara ringkas.".to_string(),
        }
    }
}