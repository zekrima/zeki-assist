use std::sync::atomic::{AtomicBool, Ordering};
use cpal;
use cpal:: traits::{DeviceTrait, HostTrait, StreamTrait};
use serde::Deserialize;
use cronique::Every;

#[derive(Deserialize, Debug)]
struct AudioConfig {
    sample_rate: u32,
    channels: u16,
    buffer_size: usize,
    enabled: bool,
}

struct AudioService {
    config: AudioConfig,
    is_recording: AtomicBool,
    audio_buffer: Mutex<Vec<f32>>,
    sample_rate: f32,
    channels: u16,
}

impl AudioService {
    fn new() -> Self {
        let host = cpal::default_host();
        let device = host.default_input_device().expect("No input device available");
        
        let config = device.default_input_config().expect("Failed to get input config");
        
        AudioService {
            config: AudioConfig {
                sample_rate: config.sample_rate().as_u32(),
                channels: config.channels(),
                buffer_size: 1024,
                enabled: true,
            },
            is_recording: AtomicBool::new(false),
            audio_buffer: Mutex::new(Vec::new()),
            sample_rate: config.sample_rate().as_f32(),
            channels: config.channels(),
        }
    }

    fn start_recording(&self) -> anyhow::Result<()> {
        if self.is_recording.load(Ordering::SeqCst) {
            return Ok(());
        }

        let self_clone = self.clone();
        self.is_recording.store(true, Ordering::SeqCst);

        let host = cpal::default_host();
        let device = host.default_input_device().expect("No input device available");
        
        let config = device.default_input_config()?;
        
        let sample_rate = config.sample_rate().to_optimal();
        let channels = config.channels();

        let mut producer: Option<cpal::Producer> = None;
        
        let err_fn = |err| {
            eprintln!("Audio error: {:?}", err);
        };

        let mut stream = match config.sample_format() {
            // Float format
            cpal::SampleFormat::F32 => {
                let stream = device.build_input_stream(
                    &cpal::StreamConfig {
                        sample_rate: cpal::SampleRate(sample_rate as u32),
                        channels,
                        buffer_size: cpal::BufferSize::Default,
                    },
                    move |data: &[f32], _: &cpal::InputCallbackInfo| {
                        if let Ok(mut buffer) = self_clone.audio_buffer.lock() {
                            let to_add = data.iter().take(self_clone.config.buffer_size - buffer.len());
                            buffer.extend(to_add.cloned());
                        }
                    },
                    err_fn,
                    None,
                )?;
                stream.play()?;
                stream
            }
            // Default format
            _ => {
                let stream = device.build_input_stream(
                    &cpal::StreamConfig {
                        sample_rate: cpal::SampleRate(sample_rate as u32),
                        channels,
                        buffer_size: cpal::BufferSize::Default,
                    },
                    move |data: &[f32], _: &cpal::InputCallbackInfo| {
                        if let Ok(mut buffer) = self_clone.audio_buffer.lock() {
                            let to_add = data.iter().take(self_clone.config.buffer_size - buffer.len());
                            buffer.extend(to_add.cloned());
                        }
                    },
                    err_fn,
                    None,
                )?;
                stream.play()?;
                stream
            }
        };

        // Start a timer to process audio every 100ms
        // In a real implementation, use cronique or tokio timer
        
        Ok(())
    }

    fn stop_recording(&self) {
        self.is_recording.store(false, Ordering::SeqCst);
    }

    fn get_recent_audio(&self) -> Vec<f32> {
        self.audio_buffer.lock().clone()
    }
}

// Audio visualization data
#[derive(Clone, Debug)]
struct VisualizationData {
    bars: Vec<f32>,
    peak: f32,
    rms: f32,
}

// Get visualization data from audio buffer
fn get_visualization(buffer: &[f32], num_bars: usize) -> VisualizationData {
    if buffer.is_empty() {
        return VisualizationData {
            bars: vec![0.0; num_bars],
            peak: 0.0,
            rms: 0.0,
        };
    }

    // Calculate RMS
    let rms: f32 = buffer.iter().map(|&x| x * x).sum::<f32>().sqrt() / buffer.len() as f32;
    
    // Calculate peak
    let peak = buffer.iter().cloned().fold(f32::MIN, |a, b| a.max(b.abs()));
    
    // Create bar graph data (simplified)
    let mut bars = vec![0.0; num_bars];
    let bar_width = buffer.len() / num_bars;
    
    for (i, bar) in bars.iter_mut().enumerate() {
        let start = i * bar_width;
        let end = std::cmp::min(start + bar_width, buffer.len());
        let sum: f32 = buffer[start..end].iter().map(|&x| x * x).sum();
        *bar = if buffer.len() > 0 { sum.sqrt() / (end - start) as f32 } else { 0.0 };
    }

    VisualizationData { bars, peak, rms }
}

// Default audio config
impl Default for AudioConfig {
    fn default() -> Self {
        AudioConfig {
            sample_rate: 44100,
            channels: 1,
            buffer_size: 1024,
            enabled: true,
        }
    }
}