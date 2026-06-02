use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{Emitter, State};

use crate::audio::{AudioDeviceInfo, AudioRecorder, AudioSourceType};
use crate::audio_output::AudioPlayer;
use crate::config::AppConfig;
use crate::providers::{
    ProviderRegistry, SpeechRequest, TranslateRequest, ChatMessage, MessageContent,
};
use crate::providers::openai::{lang_name, OpenAiProvider};
use crate::tts::get_voice_for_language;
use crate::tts as tts;

pub struct AppState {
    pub registry: ProviderRegistry,
    pub config: Mutex<AppConfig>,
    pub recorder: Mutex<AudioRecorder>,
    pub player: std::sync::Arc<Mutex<AudioPlayer>>,
}

#[derive(Serialize, Deserialize)]
pub struct VisionResult {
    pub ocr_text: String,
    pub translated_text: String,
}

#[derive(Serialize, Deserialize)]
pub struct VoiceResult {
    pub recognized_text: String,
    pub translated_text: String,
}

/// 文本翻译
#[tauri::command]
pub async fn translate_text(
    state: State<'_, AppState>,
    text: String,
    source_lang: String,
    target_lang: String,
) -> Result<String, String> {
    let config = state.config.lock().unwrap().clone();
    let provider_name = &config.default_provider;

    let provider = state
        .registry
        .get(provider_name)
        .await
        .map_err(|e| e.to_string())?;

    let req = TranslateRequest {
        text,
        source_lang,
        target_lang,
    };

    let resp = provider.translate(req).await.map_err(|e| e.to_string())?;
    Ok(resp.translated_text)
}

/// 读取图片并转为 base64
#[tauri::command]
pub async fn read_image_base64(path: String) -> Result<String, String> {
    let data = tokio::fs::read(&path).await.map_err(|e| e.to_string())?;
    Ok(STANDARD.encode(&data))
}

/// 图片 OCR + 翻译（通过文件路径）
/// 使用本地 Windows OCR 识别文字，然后通过 AI Provider 翻译
#[tauri::command]
pub async fn vision_translate(
    state: State<'_, AppState>,
    path: String,
    target_lang: String,
) -> Result<VisionResult, String> {
    // 第一步：本地 OCR 识别文字
    let ocr_text = tokio::task::spawn_blocking(move || {
        crate::ocr::recognize_text_from_image(&path)
    })
    .await
    .map_err(|e| format!("OCR 任务失败: {}", e))?
    .map_err(|e| format!("OCR 识别失败: {}", e))?;

    if ocr_text.trim().is_empty() {
        return Ok(VisionResult {
            ocr_text: String::new(),
            translated_text: "未识别到任何文字".to_string(),
        });
    }

    // 第二步：使用 AI Provider 翻译识别出的文字
    let config = state.config.lock().unwrap().clone();
    let provider_name = &config.default_provider;

    let provider = state
        .registry
        .get(provider_name)
        .await
        .map_err(|e| e.to_string())?;

    let req = TranslateRequest {
        text: ocr_text.clone(),
        source_lang: "auto".to_string(),
        target_lang,
    };

    let resp = provider.translate(req).await.map_err(|e| e.to_string())?;

    Ok(VisionResult {
        ocr_text,
        translated_text: resp.translated_text,
    })
}

/// 图片 OCR + 翻译（通过 base64 数据，用于拖拽上传）
#[tauri::command]
pub async fn vision_translate_base64(
    state: State<'_, AppState>,
    image_base64: String,
    target_lang: String,
) -> Result<VisionResult, String> {
    // 第一步：本地 OCR 识别文字
    let ocr_text = tokio::task::spawn_blocking(move || {
        crate::ocr::recognize_text_from_base64(&image_base64)
    })
    .await
    .map_err(|e| format!("OCR 任务失败: {}", e))?
    .map_err(|e| format!("OCR 识别失败: {}", e))?;

    if ocr_text.trim().is_empty() {
        return Ok(VisionResult {
            ocr_text: String::new(),
            translated_text: "未识别到任何文字".to_string(),
        });
    }

    // 第二步：使用 AI Provider 翻译
    let config = state.config.lock().unwrap().clone();
    let provider_name = &config.default_provider;

    let provider = state
        .registry
        .get(provider_name)
        .await
        .map_err(|e| e.to_string())?;

    let req = TranslateRequest {
        text: ocr_text.clone(),
        source_lang: "auto".to_string(),
        target_lang,
    };

    let resp = provider.translate(req).await.map_err(|e| e.to_string())?;

    Ok(VisionResult {
        ocr_text,
        translated_text: resp.translated_text,
    })
}

/// 列出可用的音频输入设备
#[tauri::command]
pub fn list_audio_devices() -> Result<Vec<AudioDeviceInfo>, String> {
    crate::audio::list_input_devices().map_err(|e| e.to_string())
}

/// 开始录音（使用默认设备）
#[tauri::command]
pub fn start_recording(state: State<'_, AppState>) -> Result<(), String> {
    let mut recorder = state.recorder.lock().unwrap();
    recorder.set_device(None);
    recorder.start().map_err(|e| e.to_string())
}

/// 开始录音（使用指定设备）
#[tauri::command]
pub fn start_recording_with_device(
    state: State<'_, AppState>,
    device_name: String,
) -> Result<(), String> {
    let mut recorder = state.recorder.lock().unwrap();
    recorder.set_device(Some(device_name));
    recorder.start().map_err(|e| e.to_string())
}

/// 设置音源类型（麦克风或桌面音频）
#[tauri::command]
pub fn set_audio_source_type(
    state: State<'_, AppState>,
    source_type: String,
) -> Result<(), String> {
    let mut recorder = state.recorder.lock().unwrap();
    let source = match source_type.as_str() {
        "desktop" => AudioSourceType::DesktopAudio,
        _ => AudioSourceType::Microphone,
    };
    recorder.set_source_type(source);
    Ok(())
}

/// 停止录音并流式翻译
#[tauri::command]
pub async fn stop_recording_and_translate(
    state: State<'_, AppState>,
    target_lang: String,
    window: tauri::Window,
) -> Result<VoiceResult, String> {
    let audio_data = {
        let mut recorder = state.recorder.lock().unwrap();
        recorder.stop().map_err(|e| e.to_string())?
    };

    let config = state.config.lock().unwrap().clone();
    let provider_name = &config.default_provider;

    let provider = state
        .registry
        .get(provider_name)
        .await
        .map_err(|e| e.to_string())?;

    // 语音识别
    let recognized_text = if config.speech_api.enabled && !config.speech_api.api_key.is_empty() {
        speech_to_text_with_config(&config.speech_api, audio_data)
            .await
            .map_err(|e| format!("语音识别失败: {}", e))?
    } else {
        let speech_req = SpeechRequest {
            audio_data,
            format: "wav".to_string(),
        };
        provider
            .speech_to_text(speech_req)
            .await
            .map_err(|e| {
                let err_str = e.to_string();
                if err_str.contains("404") || err_str.contains("not found") {
                    format!(
                        "当前 Provider ({}) 不支持语音识别功能。\n\
                         请在设置页面配置语音识别 API",
                        provider_name
                    )
                } else {
                    err_str
                }
            })?
    };

    // 发送识别结果
    let _ = window.emit("voice-recognized", &recognized_text);

    // 流式翻译
    let source_hint = "auto".to_string();
    let prompt = format!(
        "你是一个专业翻译。请将以下文本翻译为{}。只输出翻译结果，不要添加任何解释。\n\n{}",
        lang_name(&target_lang),
        recognized_text
    );

    let messages = vec![ChatMessage {
        role: "user".to_string(),
        content: MessageContent::Text(prompt),
    }];

    let provider = state
        .registry
        .get(provider_name)
        .await
        .map_err(|e| e.to_string())?;

    let mut translated_text = String::new();
    let window = window.clone();
    let openai_provider = provider
        .as_ref()
        .as_any()
        .downcast_ref::<OpenAiProvider>();

    if let Some(provider) = openai_provider {
        provider
            .chat_completion_streaming(messages, |chunk| {
                translated_text.push_str(&chunk);
            })
            .await
            .map_err(|e| e.to_string())?;
    } else {
        let req = TranslateRequest {
            text: recognized_text.clone(),
            source_lang: source_hint,
            target_lang: target_lang.clone(),
        };
        let resp = provider.translate(req).await.map_err(|e| e.to_string())?;
        translated_text = resp.translated_text;
        let _ = window.emit("translation-chunk", &translated_text);
    }

    Ok(VoiceResult {
        recognized_text,
        translated_text,
    })
}

/// 使用独立的语音识别 API 配置进行语音转文字
async fn speech_to_text_with_config(
    speech_config: &crate::config::SpeechApiConfig,
    audio_data: Vec<u8>,
) -> Result<String, String> {
    let client = reqwest::Client::new();
    let audio_url = format!(
        "{}/audio/transcriptions",
        speech_config.base_url.trim_end_matches('/')
    );

    let file_part = reqwest::multipart::Part::bytes(audio_data)
        .file_name("audio.wav")
        .mime_str("audio/wav")
        .map_err(|e| e.to_string())?;

    let form = reqwest::multipart::Form::new()
        .text("model", speech_config.model.clone())
        .part("file", file_part);

    let resp = client
        .post(&audio_url)
        .header(
            "Authorization",
            format!("Bearer {}", speech_config.api_key),
        )
        .multipart(form)
        .send()
        .await
        .map_err(|e| format!("请求语音识别 API 失败: {}", e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("语音识别 API 错误 {}: {}", status, text));
    }

    #[derive(serde::Deserialize)]
    struct WhisperResp {
        text: String,
    }

    let result: WhisperResp = resp
        .json()
        .await
        .map_err(|e| format!("解析语音识别结果失败: {}", e))?;

    Ok(result.text)
}

/// 获取配置
#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> Result<AppConfig, String> {
    let config = state.config.lock().unwrap().clone();
    Ok(config)
}

/// 保存配置
#[tauri::command]
pub async fn save_config(
    state: State<'_, AppState>,
    config: AppConfig,
) -> Result<(), String> {
    // 保存到文件
    config.save().map_err(|e| e.to_string())?;

    // 更新内存中的配置
    {
        let mut current = state.config.lock().unwrap();
        *current = config.clone();
    }

    // 重新初始化 Provider
    state.registry.init_from_configs(&config.providers).await;

    Ok(())
}

/// 合成语音
#[tauri::command]
pub async fn synthesize_speech(
    state: State<'_, AppState>,
    text: String,
    target_lang: String,
) -> Result<Vec<u8>, String> {
    let config = state.config.lock().unwrap().clone();
    let tts_config = &config.tts_config;

    if !tts_config.enabled {
        return Err("TTS 功能已禁用".to_string());
    }

    let voice = if tts_config.voice_name.is_empty() {
        get_voice_for_language(&target_lang, &tts_config.voice_gender)
    } else {
        tts_config.voice_name.as_str()
    };

    let rate = format!("{}{}%", if tts_config.rate >= 0 { "+" } else { "" }, tts_config.rate);
    let volume = format!("{}{}%", if tts_config.volume >= 0 { "+" } else { "" }, tts_config.volume);

    let audio_data = tts::synthesize(&text, voice, &rate, &volume)
        .await
        .map_err(|e| format!("语音合成失败: {}", e))?;

    Ok(audio_data)
}

/// 列出音频输出设备
#[tauri::command]
pub fn list_audio_output_devices() -> Result<Vec<crate::audio_output::AudioOutputDeviceInfo>, String> {
    Ok(crate::audio_output::AudioPlayer::list_output_devices())
}

/// 播放音频到指定设备
#[tauri::command]
pub fn play_audio(
    state: State<'_, AppState>,
    audio_data: Vec<u8>,
    device_index: Option<usize>,
    volume: i32,
) -> Result<(), String> {
    let player = state.player.lock().unwrap();
    player.play(device_index, &audio_data, volume)
}

/// 停止音频播放
#[tauri::command]
pub fn stop_audio(state: State<'_, AppState>) -> Result<(), String> {
    let player = state.player.lock().unwrap();
    player.stop();
    Ok(())
}

/// 检查VB-CABLE是否安装
#[tauri::command]
pub fn check_vb_cable_installed() -> Result<bool, String> {
    Ok(crate::audio_output::AudioPlayer::check_vb_cable_installed())
}

/// 安装 VB-CABLE 驱动
#[tauri::command]
pub async fn install_vb_cable_driver(window: tauri::Window) -> Result<(), String> {
    use crate::driver_installer;
    use serde_json::json;
    
    // 发送进度：开始下载
    let _ = window.emit("driver-install-progress", json!({
        "stage": "downloading",
        "message": "正在下载驱动文件...",
        "percent": 0
    }));
    
    // 下载文件
    let window_clone = window.clone();
    let archive_path = driver_installer::download_driver(move |downloaded, total| {
        let percent = ((downloaded as f64 / total as f64) * 50.0) as u8;
        let msg = format!("正在下载... {:.0}%", (downloaded as f64 / total as f64) * 100.0);
        let _ = window_clone.emit("driver-install-progress", json!({
            "stage": "downloading",
            "message": msg,
            "percent": percent
        }));
    })
    .await
    .map_err(|e| {
        let _ = window.emit("driver-install-progress", json!({
            "stage": "failed",
            "message": format!("下载失败: {}", e),
            "percent": 0
        }));
        e
    })?;
    
    // 发送进度：开始解压
    let _ = window.emit("driver-install-progress", json!({
        "stage": "extracting",
        "message": "正在解压文件...",
        "percent": 50
    }));
    
    // 解压文件
    let extract_dir = driver_installer::extract_zip(&archive_path).await.map_err(|e| {
        let _ = window.emit("driver-install-progress", json!({
            "stage": "failed",
            "message": format!("解压失败: {}", e),
            "percent": 0
        }));
        e
    })?;
    
    let _ = window.emit("driver-install-progress", json!({
        "stage": "extracting",
        "message": "解压完成",
        "percent": 80
    }));
    
    // 运行安装程序
    let _ = window.emit("driver-install-progress", json!({
        "stage": "installing",
        "message": "正在启动安装程序...",
        "percent": 90
    }));
    
    // 运行安装程序
    let setup_result = driver_installer::run_setup(&extract_dir);
    
    match setup_result {
        Ok(_exe_path) => {
            let _ = window.emit("driver-install-progress", json!({
                "stage": "completed",
                "message": "安装程序已启动",
                "percent": 100
            }));
        }
        Err(e) => {
            let _ = window.emit("driver-install-progress", json!({
                "stage": "failed",
                "message": format!("启动程序失败: {}", e),
                "percent": 0
            }));
            return Err(e);
        }
    }
    
    Ok(())
}