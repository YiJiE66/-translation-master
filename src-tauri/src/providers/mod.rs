pub mod openai;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use std::any::Any;

use crate::config::ProviderConfig;
use crate::error::{AppError, AppResult};

pub use openai::{ChatMessage, MessageContent};

/// AI Provider 支持的能力
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Capability {
    TextTranslation,
    VisionOCR,
    SpeechToText,
    StreamResponse,
}

/// 翻译请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslateRequest {
    pub text: String,
    pub source_lang: String,
    pub target_lang: String,
}

/// 视觉识别翻译请求
#[derive(Debug, Clone)]
pub struct VisionRequest {
    pub image_base64: String,
    pub target_lang: String,
}

/// 语音识别请求
#[derive(Debug, Clone)]
pub struct SpeechRequest {
    pub audio_data: Vec<u8>,
    pub format: String,
}

/// 翻译响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslateResponse {
    pub ocr_text: String,
    pub translated_text: String,
}

/// AI Provider 统一接口
#[async_trait]
pub trait AiProvider: Send + Sync {
    fn name(&self) -> &str;
    fn as_any(&self) -> &dyn Any;
    fn capabilities(&self) -> Vec<Capability>;
    async fn translate(&self, req: TranslateRequest) -> AppResult<TranslateResponse>;
    async fn vision_translate(&self, req: VisionRequest) -> AppResult<TranslateResponse>;
    async fn speech_to_text(&self, req: SpeechRequest) -> AppResult<String>;
}

/// Provider 注册表
pub struct ProviderRegistry {
    providers: RwLock<HashMap<String, Arc<dyn AiProvider>>>,
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self {
            providers: RwLock::new(HashMap::new()),
        }
    }

    /// 根据配置初始化所有 Provider
    pub async fn init_from_configs(&self, configs: &[ProviderConfig]) {
        let mut providers = self.providers.write().await;
        providers.clear();

        for config in configs {
            if !config.enabled {
                continue;
            }
            // 所有 provider 都使用 OpenAI 兼容接口
            let provider = openai::OpenAiProvider::new(
                config.name.clone(),
                config.api_key.clone(),
                config.base_url.clone(),
                config.model.clone(),
            );
            providers.insert(config.name.clone(), Arc::new(provider));
            tracing::info!("已加载 Provider: {}", config.name);
        }
    }

    /// 获取指定名称的 Provider
    pub async fn get(&self, name: &str) -> AppResult<Arc<dyn AiProvider>> {
        let providers = self.providers.read().await;
        providers
            .get(name)
            .cloned()
            .ok_or_else(|| AppError::ProviderNotFound(name.to_string()))
    }

    /// 获取所有已注册的 Provider 名称
    pub async fn list_names(&self) -> Vec<String> {
        let providers = self.providers.read().await;
        providers.keys().cloned().collect()
    }
}
