use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::error::{AppError, AppResult};
use crate::tts::TtsConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub name: String,
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeechApiConfig {
    pub enabled: bool,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

impl Default for SpeechApiConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            base_url: "https://api.siliconflow.cn/v1".to_string(),
            api_key: String::new(),
            model: "FunAudioLLM/SenseVoiceSmall".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub providers: Vec<ProviderConfig>,
    pub default_provider: String,
    pub default_target_lang: String,
    #[serde(default)]
    pub speech_api: SpeechApiConfig,
    #[serde(default)]
    pub tts_config: TtsConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            providers: vec![
                ProviderConfig {
                    name: "API 1".to_string(),
                    api_key: String::new(),
                    base_url: "https://api.openai.com/v1".to_string(),
                    model: "gpt-4o".to_string(),
                    enabled: true,
                },
                ProviderConfig {
                    name: "API 2".to_string(),
                    api_key: String::new(),
                    base_url: "https://api.deepseek.com".to_string(),
                    model: "deepseek-chat".to_string(),
                    enabled: false,
                },
            ],
            default_provider: "API 1".to_string(),
            default_target_lang: "zh".to_string(),
            speech_api: SpeechApiConfig::default(),
            tts_config: TtsConfig::default(),
        }
    }
}

impl AppConfig {
    fn config_path() -> AppResult<PathBuf> {
        let config_dir =
            dirs::config_dir().ok_or_else(|| AppError::Config("无法获取配置目录".to_string()))?;
        let app_dir = config_dir.join("translation-master");
        std::fs::create_dir_all(&app_dir)?;
        Ok(app_dir.join("config.json"))
    }

    pub fn load() -> AppResult<Self> {
        let path = Self::config_path()?;
        if path.exists() {
            let content = std::fs::read_to_string(&path)?;
            let config: AppConfig = serde_json::from_str(&content)?;
            Ok(config)
        } else {
            let config = AppConfig::default();
            config.save()?;
            Ok(config)
        }
    }

    pub fn save(&self) -> AppResult<()> {
        let path = Self::config_path()?;
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, content)?;
        Ok(())
    }
}
