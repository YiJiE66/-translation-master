use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use minimp3::{Decoder, Error as Mp3Error, Frame};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioOutputDeviceInfo {
    pub name: String,
    pub id: usize,
    pub is_default: bool,
}

pub struct AudioPlayer {
    current_stream: Arc<Mutex<Option<cpal::Stream>>>,
    is_playing: Arc<AtomicBool>,
    current_position: Arc<AtomicUsize>,
}

unsafe impl Send for AudioPlayer {}
unsafe impl Sync for AudioPlayer {}

impl AudioPlayer {
    pub fn new() -> Self {
        Self {
            current_stream: Arc::new(Mutex::new(None)),
            is_playing: Arc::new(AtomicBool::new(false)),
            current_position: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub fn list_output_devices() -> Vec<AudioOutputDeviceInfo> {
        let host = cpal::default_host();

        let default_name = if let Some(d) = host.default_output_device() {
            d.name().unwrap_or_else(|_| "Default".to_string())
        } else {
            "Default".to_string()
        };

        let mut devices = Vec::new();
        let mut id = 0;

        if let Ok(output_devices) = host.output_devices() {
            for device in output_devices {
                let name = device.name().unwrap_or_else(|_| "Unknown".to_string());
                let is_default = name == default_name;

                devices.push(AudioOutputDeviceInfo {
                    name,
                    id,
                    is_default,
                });
                id += 1;
            }
        }

        devices
    }

    pub fn get_device(&self, device_index: Option<usize>) -> Option<cpal::Device> {
        let host = cpal::default_host();

        if let Some(index) = device_index {
            if let Ok(devices) = host.output_devices() {
                for (i, device) in devices.enumerate() {
                    if i == index {
                        return Some(device);
                    }
                }
            }
        }

        host.default_output_device()
    }

    /// 播放 MP3 音频到指定输出设备
    pub fn play(
        &self,
        device_index: Option<usize>,
        mp3_data: &[u8],
        volume: i32,
    ) -> Result<(), String> {
        self.stop();

        let samples = decode_mp3(mp3_data)?;

        if samples.is_empty() {
            return Err("No audio data decoded".to_string());
        }

        let device = self
            .get_device(device_index)
            .ok_or_else(|| "No output device available".to_string())?;

        let config = device
            .default_output_config()
            .map_err(|e| e.to_string())?
            .config();

        let target_sample_rate = config.sample_rate.0;
        let channels = config.channels as usize;

        tracing::info!(
            "MP3 samples: {}, device sample_rate: {}, channels: {}",
            samples.len(),
            target_sample_rate,
            channels
        );

        let processed_samples = resample_if_needed(&samples, target_sample_rate, channels);

        let is_playing = self.is_playing.clone();
        let position = self.current_position.clone();
        let vol = volume as f32 / 100.0;

        position.store(0, Ordering::SeqCst);

        let total_samples = processed_samples.len();

        let stream = self.build_output_stream(
            &device,
            &config,
            processed_samples,
            total_samples,
            is_playing.clone(),
            position,
            vol,
        )?;

        is_playing.store(true, Ordering::SeqCst);

        if let Ok(mut guard) = self.current_stream.lock() {
            *guard = Some(stream);
        }

        Ok(())
    }

    fn build_output_stream(
        &self,
        device: &cpal::Device,
        config: &cpal::StreamConfig,
        samples: Vec<f32>,
        total_samples: usize,
        is_playing: Arc<AtomicBool>,
        position: Arc<AtomicUsize>,
        volume: f32,
    ) -> Result<cpal::Stream, String> {
        let samples = Arc::new(samples);
        let samples_clone = samples.clone();

        let err_fn = |err| eprintln!("Audio stream error: {}", err);

        let stream = device
            .build_output_stream(
                config,
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    if !is_playing.load(Ordering::SeqCst) {
                        for frame in data.iter_mut() {
                            *frame = 0.0;
                        }
                        return;
                    }

                    let current_pos = position.load(Ordering::SeqCst);

                    for (i, frame) in data.iter_mut().enumerate() {
                        let idx = current_pos + i;

                        if idx < total_samples {
                            *frame = samples_clone[idx] * volume;
                        } else {
                            *frame = 0.0;
                        }
                    }

                    let written = data.len();
                    position.fetch_add(written, Ordering::SeqCst);
                },
                err_fn,
                None,
            )
            .map_err(|e| e.to_string())?;

        stream.play().map_err(|e| e.to_string())?;

        Ok(stream)
    }

    pub fn stop(&self) {
        self.is_playing.store(false, Ordering::SeqCst);
        self.current_position.store(0, Ordering::SeqCst);

        if let Ok(mut guard) = self.current_stream.lock() {
            if let Some(stream) = guard.take() {
                drop(stream);
            }
        }
    }

    pub fn is_playing(&self) -> bool {
        self.is_playing.load(Ordering::SeqCst)
    }

    pub fn check_vb_cable_installed() -> bool {
        let host = cpal::default_host();

        if let Ok(devices) = host.output_devices() {
            for device in devices {
                if let Ok(name) = device.name() {
                    if name.contains("CABLE") || name.contains("Virtual Cable") {
                        return true;
                    }
                }
            }
        }

        if let Ok(devices) = host.input_devices() {
            for device in devices {
                if let Ok(name) = device.name() {
                    if name.contains("CABLE") || name.contains("Virtual Cable") {
                        return true;
                    }
                }
            }
        }

        false
    }
}

impl Default for AudioPlayer {
    fn default() -> Self {
        Self::new()
    }
}

fn decode_mp3(mp3_data: &[u8]) -> Result<Vec<f32>, String> {
    let cursor = std::io::Cursor::new(mp3_data);
    let mut decoder = Decoder::new(cursor);

    let mut samples = Vec::new();
    let mut sample_rate = 0;

    loop {
        match decoder.next_frame() {
            Ok(Frame {
                data,
                channels,
                sample_rate: sr,
                ..
            }) => {
                if sample_rate == 0 {
                    sample_rate = sr as i32;
                    tracing::info!(
                        "MP3 decoded: sample_rate={}, channels={}",
                        sample_rate,
                        channels
                    );
                }

                let channel_count = channels as usize;

                for chunk in data.chunks(channel_count) {
                    let avg: f32 =
                        chunk.iter().map(|&s| s as f32 / 32768.0).sum::<f32>() / chunk.len() as f32;
                    samples.push(avg);
                }
            }
            Err(Mp3Error::Eof) => break,
            Err(e) => return Err(format!("MP3 decode error: {:?}", e)),
        }
    }

    if samples.is_empty() {
        return Err("Failed to decode any audio frames".to_string());
    }

    Ok(samples)
}

fn resample_if_needed(samples: &[f32], target_sample_rate: u32, channels: usize) -> Vec<f32> {
    let target_sample_rate = target_sample_rate as i32;
    const MP3_SAMPLE_RATE: i32 = 24000;

    if target_sample_rate == MP3_SAMPLE_RATE {
        if channels == 2 {
            let mut result = Vec::with_capacity(samples.len() * 2);
            for &sample in samples {
                result.push(sample);
                result.push(sample);
            }
            return result;
        } else {
            return samples.to_vec();
        }
    }

    let ratio = target_sample_rate as f32 / MP3_SAMPLE_RATE as f32;
    let new_len = (samples.len() as f32 * ratio) as usize;

    let mut result = Vec::with_capacity(new_len * channels.max(1));

    for i in 0..new_len {
        let src_idx = (i as f32 / ratio) as usize;
        let sample = samples.get(src_idx).copied().unwrap_or(0.0);

        if channels == 2 {
            result.push(sample);
            result.push(sample);
        } else {
            result.push(sample);
        }
    }

    tracing::info!(
        "Resampled: {} -> {}Hz, {} -> {} samples",
        MP3_SAMPLE_RATE,
        target_sample_rate,
        samples.len(),
        result.len()
    );

    result
}
