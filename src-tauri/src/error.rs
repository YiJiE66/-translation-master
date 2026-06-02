use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("HTTP 请求失败: {0}")]
    Http(#[from] reqwest::Error),

    #[error("JSON 解析失败: {0}")]
    Json(#[from] serde_json::Error),

    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("图片处理错误: {0}")]
    Image(#[from] image::ImageError),

    #[error("Provider 错误: {0}")]
    Provider(String),

    #[error("配置错误: {0}")]
    Config(String),

    #[error("音频错误: {0}")]
    Audio(String),

    #[error("未找到 Provider: {0}")]
    ProviderNotFound(String),

    #[error("{0}")]
    General(String),
}

impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    {
        serializer.serialize_str(self.to_string().as_ref())
    }
}

pub type AppResult<T> = Result<T, AppError>;
