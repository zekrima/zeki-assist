// Module declarations
pub mod main;
pub mod tray;
pub mod services;

// Re-export useful types
pub use services::audio_viz::{AudioService, VisualizationData, get_visualization};
pub use services::cicada::{CicadaService, CicadaMode, TranscriptionResult, TranslationPair, CicadaConfig};