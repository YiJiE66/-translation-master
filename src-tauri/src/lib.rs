pub mod audio;
pub mod audio_output;
pub mod commands;
pub mod config;
pub mod driver_installer;
pub mod error;
pub mod ocr;
pub mod providers;
pub mod tts;

use audio_output::AudioPlayer;
use commands::AppState;
use config::AppConfig;
use providers::ProviderRegistry;
use std::sync::{Arc, Mutex};

pub fn run() {
    tracing_subscriber::fmt::init();

    let config = AppConfig::load().unwrap_or_default();
    let registry = ProviderRegistry::new();

    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        registry.init_from_configs(&config.providers).await;
    });

    let state = AppState {
        registry,
        config: Mutex::new(config),
        recorder: Mutex::new(audio::AudioRecorder::new()),
        player: Arc::new(Mutex::new(AudioPlayer::new())),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::translate_text,
            commands::read_image_base64,
            commands::vision_translate,
            commands::vision_translate_base64,
            commands::list_audio_devices,
            commands::list_audio_output_devices,
            commands::start_recording,
            commands::start_recording_with_device,
            commands::set_audio_source_type,
            commands::stop_recording_and_translate,
            commands::get_config,
            commands::save_config,
            commands::synthesize_speech,
            commands::play_audio,
            commands::stop_audio,
            commands::check_vb_cable_installed,
            commands::install_vb_cable_driver,
        ])
        .run(tauri::generate_context!())
        .expect("启动应用失败");
}