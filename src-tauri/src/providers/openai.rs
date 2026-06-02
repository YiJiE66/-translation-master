use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::any::Any;

use super::{
    AiProvider, AppResult, Capability, SpeechRequest, TranslateRequest, TranslateResponse,
    VisionRequest,
};
use crate::error::AppError;

/// OpenAI 兼容 Provider（同时支持 DeepSeek、Qwen 等兼容 API）
pub struct OpenAiProvider {
    name: String,
    api_key: String,
    base_url: String,
    model: String,
    client: Client,
}

impl OpenAiProvider {
    pub fn new(name: String, api_key: String, base_url: String, model: String) -> Self {
        Self {
            name,
            api_key,
            base_url,
            model,
            client: Client::new(),
        }
    }

    fn chat_url(&self) -> String {
        format!("{}/chat/completions", self.base_url.trim_end_matches('/'))
    }

    fn audio_url(&self) -> String {
        format!(
            "{}/audio/transcriptions",
            self.base_url.trim_end_matches('/')
        )
    }

    async fn chat_completion(&self, messages: Vec<ChatMessage>, stream: bool) -> AppResult<String> {
        let body = ChatRequest {
            model: self.model.clone(),
            messages,
            max_tokens: Some(4096),
            stream: if stream { Some(true) } else { None },
        };

        let resp = self
            .client
            .post(&self.chat_url())
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::Provider(format!(
                "API 返回错误 {}: {}",
                status, text
            )));
        }

        let chat_resp: ChatResponse = resp.json().await?;
        let content = chat_resp
            .choices
            .first()
            .and_then(|c| c.message.content.clone())
            .unwrap_or_default();

        Ok(content)
    }

    pub async fn chat_completion_streaming(
        &self,
        messages: Vec<ChatMessage>,
        mut on_chunk: impl FnMut(String) + Send,
    ) -> AppResult<()> {
        let body = ChatRequest {
            model: self.model.clone(),
            messages,
            max_tokens: Some(4096),
            stream: Some(true),
        };

        let resp = self
            .client
            .post(&self.chat_url())
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::Provider(format!(
                "API 返回错误 {}: {}",
                status, text
            )));
        }

use futures::stream::StreamExt;
        
        let mut stream = resp.bytes_stream();
        let mut buffer = String::new();

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| AppError::Provider(e.to_string()))?;
            let text = String::from_utf8_lossy(&chunk);
            buffer.push_str(&text);

            while let Some(newline_pos) = buffer.find('\n') {
                let line = buffer.drain(..newline_pos + 1).collect::<String>();
                if line.starts_with("data: ") {
                    let data = line.trim_start_matches("data: ");
                    if data == "[DONE]" {
                        return Ok(());
                    }
                    if let Ok(chunk_resp) = serde_json::from_str::<StreamChunk>(data) {
                        if let Some(choice) = chunk_resp.choices.first() {
                            if let Some(delta) = &choice.delta.content {
                                on_chunk(delta.clone());
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }
}

#[async_trait]
impl AiProvider for OpenAiProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn capabilities(&self) -> Vec<Capability> {
        vec![
            Capability::TextTranslation,
            Capability::VisionOCR,
            Capability::SpeechToText,
        ]
    }

    async fn translate(&self, req: TranslateRequest) -> AppResult<TranslateResponse> {
        let source_hint = if req.source_lang == "auto" {
            String::new()
        } else {
            format!("源语言: {}", req.source_lang)
        };

        let prompt = format!(
            "你是一个专业翻译。请将以下文本翻译为{}。{}\n只输出翻译结果，不要添加任何解释。\n\n{}",
            lang_name(&req.target_lang),
            source_hint,
            req.text
        );

        let messages = vec![ChatMessage {
            role: "user".to_string(),
            content: MessageContent::Text(prompt),
        }];

        let result = self.chat_completion(messages, false).await?;

        Ok(TranslateResponse {
            ocr_text: req.text,
            translated_text: result,
        })
    }

    async fn vision_translate(&self, req: VisionRequest) -> AppResult<TranslateResponse> {
        let prompt = format!(
            "请识别这张图片中的所有文字，然后将识别出的文字翻译为{}。\n\
             请按以下格式输出：\n\
             [识别文字]\n<识别出的原文>\n\n[翻译结果]\n<翻译后的文字>",
            lang_name(&req.target_lang)
        );

        let messages = vec![ChatMessage {
            role: "user".to_string(),
            content: MessageContent::Parts(vec![
                ContentPart::Text { text: prompt },
                ContentPart::ImageUrl {
                    image_url: ImageUrl {
                        url: format!("data:image/png;base64,{}", req.image_base64),
                    },
                },
            ]),
        }];

        let result = self.chat_completion(messages, false).await?;

        // 解析返回结果，分离 OCR 文字和翻译
        let (ocr_text, translated_text) = parse_vision_result(&result);

        Ok(TranslateResponse {
            ocr_text,
            translated_text,
        })
    }

    async fn speech_to_text(&self, req: SpeechRequest) -> AppResult<String> {
        let file_part = reqwest::multipart::Part::bytes(req.audio_data)
            .file_name(format!("audio.{}", req.format))
            .mime_str(&format!("audio/{}", req.format))
            .map_err(|e| AppError::Provider(e.to_string()))?;

        let form = reqwest::multipart::Form::new()
            .text("model", "whisper-1")
            .text("language", "auto")
            .part("file", file_part);

        let resp = self
            .client
            .post(&self.audio_url())
            .header("Authorization", format!("Bearer {}", self.api_key))
            .multipart(form)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::Provider(format!(
                "Whisper API 错误 {}: {}",
                status, text
            )));
        }

        let stt_resp: WhisperResponse = resp.json().await?;
        Ok(stt_resp.text)
    }
}

// --- API 数据结构 ---

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stream: Option<bool>,
}

#[derive(Serialize, Clone)]
pub struct ChatMessage {
    pub role: String,
    pub content: MessageContent,
}

#[derive(Serialize, Clone)]
#[serde(untagged)]
pub enum MessageContent {
    Text(String),
    Parts(Vec<ContentPart>),
}

#[derive(Serialize, Clone)]
#[serde(tag = "type")]
pub enum ContentPart {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(rename = "image_url")]
    ImageUrl { image_url: ImageUrl },
}

#[derive(Serialize, Clone)]
pub struct ImageUrl {
    url: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatMessageResp,
}

#[derive(Deserialize)]
struct ChatMessageResp {
    content: Option<String>,
}

#[derive(Deserialize)]
struct StreamChunk {
    choices: Vec<StreamChoice>,
}

#[derive(Deserialize)]
struct StreamChoice {
    delta: StreamDelta,
}

#[derive(Deserialize)]
struct StreamDelta {
    content: Option<String>,
}

#[derive(Deserialize)]
struct WhisperResponse {
    text: String,
}

// --- 辅助函数 ---

pub fn lang_name(code: &str) -> &str {
    match code {
        "zh" => "中文",
        "en" => "英语",
        "ja" => "日语",
        "ko" => "韩语",
        "fr" => "法语",
        "de" => "德语",
        "es" => "西班牙语",
        "ru" => "俄语",
        "ar" => "阿拉伯语",
        _ => code,
    }
}

fn parse_vision_result(result: &str) -> (String, String) {
    // 尝试解析 [识别文字] 和 [翻译结果] 格式
    if let Some(ocr_start) = result.find("[识别文字]") {
        let after_ocr = &result[ocr_start + "[识别文字]".len()..];
        if let Some(trans_start) = after_ocr.find("[翻译结果]") {
            let ocr = after_ocr[..trans_start].trim().to_string();
            let translated = after_ocr[trans_start + "[翻译结果]".len()..]
                .trim()
                .to_string();
            return (ocr, translated);
        }
    }
    // 无法解析时，整体作为翻译结果
    (String::new(), result.to_string())
}
