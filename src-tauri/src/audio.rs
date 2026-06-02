use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde::{Deserialize, Serialize};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use crate::error::{AppError, AppResult};

enum RecorderCommand {
    Stop,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AudioSourceType {
    Microphone,
    DesktopAudio,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDeviceInfo {
    pub name: String,
    pub is_input: bool,
    pub is_default: bool,
    pub source_type: AudioSourceType,
}

pub struct AudioRecorder {
    samples: Arc<Mutex<Vec<f32>>>,
    stop_tx: Option<mpsc::Sender<RecorderCommand>>,
    thread_error: Arc<Mutex<Option<String>>>,
    actual_sample_rate: Arc<Mutex<u32>>,
    selected_device: Option<String>,
    source_type: AudioSourceType,
}

unsafe impl Send for AudioRecorder {}
unsafe impl Sync for AudioRecorder {}

impl AudioRecorder {
    pub fn new() -> Self {
        Self {
            samples: Arc::new(Mutex::new(Vec::new())),
            stop_tx: None,
            thread_error: Arc::new(Mutex::new(None)),
            actual_sample_rate: Arc::new(Mutex::new(16000)),
            selected_device: None,
            source_type: AudioSourceType::Microphone,
        }
    }

    pub fn set_device(&mut self, device_name: Option<String>) {
        self.selected_device = device_name;
    }

    pub fn set_source_type(&mut self, source_type: AudioSourceType) {
        self.source_type = source_type;
    }

    pub fn get_source_type(&self) -> AudioSourceType {
        self.source_type.clone()
    }

    pub fn start(&mut self) -> AppResult<()> {
        if self.stop_tx.is_some() {
            return Err(AppError::Audio("已经在录音中".to_string()));
        }

        let samples = self.samples.clone();
        let thread_error = self.thread_error.clone();
        let actual_sample_rate = self.actual_sample_rate.clone();
        let device_name = self.selected_device.clone();
        let source_type = self.source_type.clone();

        {
            let mut s = samples.lock().unwrap();
            s.clear();
        }
        {
            let mut e = thread_error.lock().unwrap();
            *e = None;
        }

        let (stop_tx, stop_rx) = mpsc::channel::<RecorderCommand>();

        std::thread::spawn(move || {
            let result = match source_type {
                AudioSourceType::DesktopAudio => {
                    run_desktop_audio_capture(samples, actual_sample_rate, stop_rx)
                }
                AudioSourceType::Microphone => {
                    run_microphone_recording(samples, actual_sample_rate, stop_rx, device_name)
                }
            };
            if let Err(e) = result {
                let err_msg = e.to_string();
                tracing::error!("录音线程错误: {}", err_msg);
                let mut te = thread_error.lock().unwrap();
                *te = Some(err_msg);
            }
        });

        self.stop_tx = Some(stop_tx);
        tracing::info!("录音已开始");
        Ok(())
    }

    pub fn stop(&mut self) -> AppResult<Vec<u8>> {
        let stop_tx = self
            .stop_tx
            .take()
            .ok_or_else(|| AppError::Audio("当前没有在录音".to_string()))?;

        let _ = stop_tx.send(RecorderCommand::Stop);
        std::thread::sleep(std::time::Duration::from_millis(300));

        tracing::info!("录音已停止");

        {
            let te = self.thread_error.lock().unwrap();
            if let Some(ref err) = *te {
                return Err(AppError::Audio(format!("录音过程中出错: {}", err)));
            }
        }

        let samples = self.samples.lock().unwrap();
        if samples.is_empty() {
            return Err(AppError::Audio("没有录到音频数据".to_string()));
        }

        let sample_rate = *self.actual_sample_rate.lock().unwrap();
        tracing::info!("录音采样率: {}, 采样数: {}", sample_rate, samples.len());

        let wav_data = encode_wav(&samples, sample_rate)?;
        Ok(wav_data)
    }
}

pub fn list_input_devices() -> AppResult<Vec<AudioDeviceInfo>> {
    let host = cpal::default_host();
    let default_device = host.default_input_device();
    let default_name = default_device
        .as_ref()
        .and_then(|d| d.name().ok())
        .unwrap_or_default();

    let mut devices = Vec::new();

    // 麦克风设备
    if let Ok(input_devices) = host.input_devices() {
        for device in input_devices {
            if let Ok(name) = device.name() {
                devices.push(AudioDeviceInfo {
                    is_default: name == default_name,
                    name,
                    is_input: true,
                    source_type: AudioSourceType::Microphone,
                });
            }
        }
    }

    // 桌面音频（渲染设备）
    if let Ok(render_devices) = host.output_devices() {
        for device in render_devices {
            if let Ok(name) = device.name() {
                if !name.to_lowercase().contains("dummy") && !name.to_lowercase().contains("null") {
                    devices.push(AudioDeviceInfo {
                        is_default: false,
                        name: format!("[桌面音频] {}", name),
                        is_input: false,
                        source_type: AudioSourceType::DesktopAudio,
                    });
                }
            }
        }
    }

    if devices.is_empty() {
        tracing::warn!("未找到任何音频设备");
    }

    Ok(devices)
}

fn find_microphone_by_name(name: &str) -> AppResult<cpal::Device> {
    let host = cpal::default_host();
    if let Ok(devices) = host.input_devices() {
        for device in devices {
            if let Ok(dev_name) = device.name() {
                if dev_name == name {
                    return Ok(device);
                }
            }
        }
    }
    Err(AppError::Audio(format!("未找到麦克风设备: {}", name)))
}

fn run_microphone_recording(
    samples: Arc<Mutex<Vec<f32>>>,
    actual_sample_rate: Arc<Mutex<u32>>,
    stop_rx: mpsc::Receiver<RecorderCommand>,
    device_name: Option<String>,
) -> AppResult<()> {
    let host = cpal::default_host();

    let device = if let Some(ref name) = device_name {
        let clean_name = name.trim_start_matches("[桌面音频] ");
        tracing::info!("使用指定麦克风设备: {}", clean_name);
        find_microphone_by_name(clean_name)?
    } else {
        tracing::info!("使用默认麦克风设备");
        host.default_input_device()
            .ok_or_else(|| AppError::Audio("未找到默认输入设备".to_string()))?
    };

    if let Ok(name) = device.name() {
        tracing::info!("实际使用设备: {}", name);
    }

    let supported_config = device
        .default_input_config()
        .map_err(|e| AppError::Audio(format!("获取设备默认配置失败: {}", e)))?;

    let sample_rate = supported_config.sample_rate().0;
    let channels = supported_config.channels();
    let sample_format = supported_config.sample_format();

    tracing::info!(
        "设备配置 - 采样率: {}, 通道数: {}, 格式: {:?}",
        sample_rate,
        channels,
        sample_format
    );

    {
        let mut sr = actual_sample_rate.lock().unwrap();
        *sr = sample_rate;
    }

    let config = cpal::StreamConfig {
        channels,
        sample_rate: cpal::SampleRate(sample_rate),
        buffer_size: cpal::BufferSize::Default,
    };

    let channels_count = channels as usize;
    let samples_clone = samples.clone();

    let stream = match sample_format {
        cpal::SampleFormat::F32 => device.build_input_stream(
            &config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                let mut s = samples_clone.lock().unwrap();
                if channels_count == 1 {
                    s.extend_from_slice(data);
                } else {
                    for chunk in data.chunks(channels_count) {
                        if let Some(&sample) = chunk.first() {
                            s.push(sample);
                        }
                    }
                }
            },
            |err| {
                tracing::error!("录音流错误: {}", err);
            },
            None,
        ),
        cpal::SampleFormat::I16 => device.build_input_stream(
            &config,
            move |data: &[i16], _: &cpal::InputCallbackInfo| {
                let mut s = samples_clone.lock().unwrap();
                for (i, &sample) in data.iter().enumerate() {
                    if channels_count == 1 || i % channels_count == 0 {
                        s.push(sample as f32 / i16::MAX as f32);
                    }
                }
            },
            |err| {
                tracing::error!("录音流错误: {}", err);
            },
            None,
        ),
        cpal::SampleFormat::U16 => device.build_input_stream(
            &config,
            move |data: &[u16], _: &cpal::InputCallbackInfo| {
                let mut s = samples_clone.lock().unwrap();
                for (i, &sample) in data.iter().enumerate() {
                    if channels_count == 1 || i % channels_count == 0 {
                        let normalized = (sample as f32 / u16::MAX as f32) * 2.0 - 1.0;
                        s.push(normalized);
                    }
                }
            },
            |err| {
                tracing::error!("录音流错误: {}", err);
            },
            None,
        ),
        _ => {
            return Err(AppError::Audio(format!(
                "不支持的音频格式: {:?}",
                sample_format
            )))
        }
    }
    .map_err(|e| AppError::Audio(format!("创建录音流失败: {}", e)))?;

    stream
        .play()
        .map_err(|e| AppError::Audio(format!("启动录音失败: {}", e)))?;
    tracing::info!("麦克风录音流已启动");

    let _ = stop_rx.recv();
    drop(stream);
    Ok(())
}

fn run_desktop_audio_capture(
    samples: Arc<Mutex<Vec<f32>>>,
    actual_sample_rate: Arc<Mutex<u32>>,
    stop_rx: mpsc::Receiver<RecorderCommand>,
) -> AppResult<()> {
    #[cfg(windows)]
    {
        run_wasapi_loopback_capture(samples, actual_sample_rate, stop_rx)
    }

    #[cfg(not(windows))]
    {
        let _ = (samples, actual_sample_rate, stop_rx);
        Err(AppError::Audio("桌面音频捕获仅在Windows上支持".to_string()))
    }
}

#[cfg(windows)]
fn run_wasapi_loopback_capture(
    samples: Arc<Mutex<Vec<f32>>>,
    actual_sample_rate: Arc<Mutex<u32>>,
    stop_rx: mpsc::Receiver<RecorderCommand>,
) -> AppResult<()> {
    use wasapi::{Direction, SampleType, StreamMode};

    let _ = wasapi::initialize_mta();

    // 获取默认渲染设备
    let enumerator = wasapi::DeviceEnumerator::new()
        .map_err(|e| AppError::Audio(format!("创建设备枚举器失败: {}", e)))?;
    let device = enumerator
        .get_default_device(&Direction::Render)
        .map_err(|e| AppError::Audio(format!("获取默认输出设备失败: {}", e)))?;

    // 从设备获取 AudioClient
    let mut audio_client = device
        .get_iaudioclient()
        .map_err(|e| AppError::Audio(format!("创建音频客户端失败: {}", e)))?;

    // 使用设备的混合格式（共享模式下最可靠）
    let mix_format = audio_client
        .get_mixformat()
        .map_err(|e| AppError::Audio(format!("获取混合格式失败: {}", e)))?;

    let sample_rate = mix_format.get_samplespersec();
    let channels = mix_format.get_nchannels() as usize;
    let bits = mix_format.get_bitspersample();
    let valid_bits = mix_format.get_validbitspersample();
    let sample_type = mix_format.get_subformat().unwrap_or(SampleType::Float);

    tracing::info!(
        "桌面音频格式 - 采样率: {}, 通道: {}, 位深: {}/{}, 类型: {:?}",
        sample_rate,
        channels,
        valid_bits,
        bits,
        sample_type
    );

    {
        let mut sr = actual_sample_rate.lock().unwrap();
        *sr = sample_rate;
    }

    // 用 EventsShared 模式初始化，Direction::Capture 触发 loopback 标志
    let mode = StreamMode::EventsShared {
        autoconvert: true,
        buffer_duration_hns: 0,
    };
    audio_client
        .initialize_client(&mix_format, &Direction::Capture, &mode)
        .map_err(|e| AppError::Audio(format!("初始化音频客户端失败: {}", e)))?;

    let event_handle = audio_client
        .set_get_eventhandle()
        .map_err(|e| AppError::Audio(format!("创建事件句柄失败: {}", e)))?;

    let buffer_size = audio_client
        .get_buffer_size()
        .map_err(|e| AppError::Audio(format!("获取缓冲区大小失败: {}", e)))?;

    let capture_client = audio_client
        .get_audiocaptureclient()
        .map_err(|e| AppError::Audio(format!("获取捕获客户端失败: {}", e)))?;

    audio_client
        .start_stream()
        .map_err(|e| AppError::Audio(format!("启动捕获失败: {}", e)))?;

    tracing::info!("桌面音频 loopback 已启动, buffer_size={}", buffer_size);

    let stop_flag = Arc::new(Mutex::new(false));
    let stop_flag_clone = stop_flag.clone();

    std::thread::spawn(move || {
        if stop_rx.recv().is_ok() {
            let mut flag = stop_flag_clone.lock().unwrap();
            *flag = true;
        }
    });

    let bytes_per_frame = (channels * (bits as usize) / 8) as usize;
    let mut capture_buf = vec![0u8; buffer_size as usize * bytes_per_frame];
    let max_samples = sample_rate as usize * 300; // 最多5分钟
    let mut total_samples: Vec<f32> = Vec::new();

    loop {
        if total_samples.len() >= max_samples {
            break;
        }

        {
            let flag = stop_flag.lock().unwrap();
            if *flag {
                break;
            }
        }

        // 等待事件，超时100ms
        if event_handle.wait_for_event(100).is_err() {
            continue;
        }

        // 读取所有可用的包
        loop {
            let packet_size = match capture_client.get_next_packet_size() {
                Ok(Some(0)) | Ok(None) => break,
                Ok(Some(n)) => n,
                Err(_) => break,
            };

            let needed = packet_size as usize * bytes_per_frame;
            if capture_buf.len() < needed {
                capture_buf.resize(needed, 0);
            }

            let (frames_read, _info) = match capture_client.read_from_device(&mut capture_buf) {
                Ok(r) => r,
                Err(_) => break,
            };

            if frames_read == 0 {
                break;
            }

            let byte_count = frames_read as usize * bytes_per_frame;
            let raw = &capture_buf[..byte_count];

            // 将原始字节转为 f32 单声道采样
            match sample_type {
                SampleType::Float => {
                    for frame in raw.chunks_exact(bytes_per_frame) {
                        let mut sum = 0.0f32;
                        for ch in 0..channels {
                            let offset = ch * 4;
                            if offset + 4 <= frame.len() {
                                let val = f32::from_le_bytes([
                                    frame[offset],
                                    frame[offset + 1],
                                    frame[offset + 2],
                                    frame[offset + 3],
                                ]);
                                sum += val;
                            }
                        }
                        total_samples.push(sum / channels as f32);
                    }
                }
                SampleType::Int => {
                    let bytes_per_sample = (bits as usize) / 8;
                    for frame in raw.chunks_exact(bytes_per_frame) {
                        let mut sum = 0.0f32;
                        for ch in 0..channels {
                            let offset = ch * bytes_per_sample;
                            let val = match bytes_per_sample {
                                2 => {
                                    let s = i16::from_le_bytes([frame[offset], frame[offset + 1]]);
                                    s as f32 / i16::MAX as f32
                                }
                                3 => {
                                    let s = ((frame[offset] as i32)
                                        | ((frame[offset + 1] as i32) << 8)
                                        | ((frame[offset + 2] as i32) << 16))
                                        << 8
                                        >> 8; // sign extend
                                    s as f32 / 8388607.0
                                }
                                4 => {
                                    let s = i32::from_le_bytes([
                                        frame[offset],
                                        frame[offset + 1],
                                        frame[offset + 2],
                                        frame[offset + 3],
                                    ]);
                                    s as f32 / i32::MAX as f32
                                }
                                _ => 0.0,
                            };
                            sum += val;
                        }
                        total_samples.push(sum / channels as f32);
                    }
                }
            }
        }
    }

    audio_client.stop_stream().ok();

    let mut s = samples.lock().unwrap();
    s.extend_from_slice(&total_samples);
    tracing::info!("桌面音频捕获完成, 采样数: {}", total_samples.len());

    Ok(())
}

fn encode_wav(samples: &[f32], sample_rate: u32) -> AppResult<Vec<u8>> {
    let mut buffer = Vec::new();
    let cursor = std::io::Cursor::new(&mut buffer);

    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut writer =
        hound::WavWriter::new(cursor, spec).map_err(|e| AppError::Audio(e.to_string()))?;

    for &sample in samples {
        let amplitude = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        writer
            .write_sample(amplitude)
            .map_err(|e| AppError::Audio(e.to_string()))?;
    }

    writer
        .finalize()
        .map_err(|e| AppError::Audio(e.to_string()))?;

    Ok(buffer)
}
