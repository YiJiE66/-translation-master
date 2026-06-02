use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use crossbeam::channel::{bounded, Sender};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioLoopbackConfig {
    pub enabled: bool,
    pub source_device_index: Option<usize>,
    pub tts_volume: i32,
    pub mic_volume: i32,
    pub target_device_index: Option<usize>,
}

impl Default for AudioLoopbackConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            source_device_index: None,
            tts_volume: 70,
            mic_volume: 70,
            target_device_index: None,
        }
    }
}

pub struct AudioLoopback {
    is_running: Arc<AtomicBool>,
    mic_sender: Arc<Mutex<Option<Sender<Vec<f32>>>>>,
    mic_stream: Arc<Mutex<Option<cpal::Stream>>>,
}

unsafe impl Send for AudioLoopback {}
unsafe impl Sync for AudioLoopback {}

impl AudioLoopback {
    pub fn new() -> Self {
        Self {
            is_running: Arc::new(AtomicBool::new(false)),
            mic_sender: Arc::new(Mutex::new(None)),
            mic_stream: Arc::new(Mutex::new(None)),
        }
    }

    pub fn list_input_devices() -> Vec<AudioDeviceInfo> {
        let host = cpal::default_host();
        let default_device = host.default_input_device();

        let default_name = default_device
            .and_then(|d| d.name().ok())
            .unwrap_or_default();

        let mut devices = Vec::new();
        let mut id = 0;

        if let Ok(input_devices) = host.input_devices() {
            for device in input_devices {
                let name = device.name().unwrap_or_else(|_| "Unknown".to_string());
                let is_default = name == default_name;

                devices.push(AudioDeviceInfo {
                    name,
                    id,
                    is_default,
                });
                id += 1;
            }
        }

        devices
    }

    pub fn start_capture(
        &self,
        device_index: Option<usize>,
        sender: Sender<Vec<f32>>,
    ) -> Result<(), String> {
        self.stop();

        let host = cpal::default_host();

        let device = if let Some(index) = device_index {
            if let Ok(devices) = host.input_devices() {
                devices.skip(index).next()
            } else {
                None
            }
        } else {
            host.default_input_device()
        }
        .ok_or("No input device available")?;

        let config = device
            .default_input_config()
            .map_err(|e| e.to_string())?
            .config();

        let channels = config.channels as usize;
        let sample_rate = config.sample_rate.0;

        let sender_clone = sender.clone();
        let is_running = self.is_running.clone();

        let stream = device
            .build_input_stream(
                &config,
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    if !is_running.load(Ordering::SeqCst) {
                        return;
                    }

                    let samples: Vec<f32> = if channels == 2 {
                        let mut mono = Vec::with_capacity(data.len() / channels);
                        for chunk in data.chunks(channels) {
                            let avg: f32 = chunk.iter().sum::<f32>() / channels as f32;
                            mono.push(avg);
                        }
                        mono
                    } else {
                        data.to_vec()
                    };

                    let _ = sender_clone.send(samples);
                },
                |err| eprintln!("Audio input stream error: {}", err),
                None,
            )
            .map_err(|e| e.to_string())?;

        stream.play().map_err(|e| e.to_string())?;

        self.is_running.store(true, Ordering::SeqCst);

        if let Ok(mut guard) = self.mic_sender.lock() {
            *guard = Some(sender);
        }

        if let Ok(mut guard) = self.mic_stream.lock() {
            *guard = Some(stream);
        }

        Ok(())
    }

    pub fn stop(&self) {
        self.is_running.store(false, Ordering::SeqCst);

        if let Ok(mut guard) = self.mic_stream.lock() {
            if let Some(stream) = guard.take() {
                drop(stream);
            }
        }

        if let Ok(mut guard) = self.mic_sender.lock() {
            *guard = None;
        }
    }

    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::SeqCst)
    }
}

impl Default for AudioLoopback {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDeviceInfo {
    pub name: String,
    pub id: usize,
    pub is_default: bool,
}
