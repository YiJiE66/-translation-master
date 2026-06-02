use crate::error::{AppError, AppResult};

/// 使用 Windows.Media.Ocr API 进行本地 OCR 识别
#[cfg(windows)]
pub fn recognize_text_from_image(image_path: &str) -> AppResult<String> {
    // 在独立线程中运行 Windows Runtime 调用
    let path = image_path.to_string();
    let result = std::thread::spawn(move || -> AppResult<String> {
        windows_ocr_inner(&path)
    })
    .join()
    .map_err(|_| AppError::General("OCR 线程崩溃".to_string()))?;

    result
}

#[cfg(windows)]
fn windows_ocr_inner(image_path: &str) -> AppResult<String> {
    use windows::core::HSTRING;
    use windows::Graphics::Imaging::BitmapDecoder;
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::FileAccessMode;
    use windows::Storage::StorageFile;

    // 打开文件
    let path = HSTRING::from(image_path);
    let file = StorageFile::GetFileFromPathAsync(&path)
        .map_err(|e| AppError::General(format!("打开文件失败: {}", e)))?
        .get()
        .map_err(|e| AppError::General(format!("打开文件失败: {}", e)))?;

    // 打开文件流
    let stream = file
        .OpenAsync(FileAccessMode::Read)
        .map_err(|e| AppError::General(format!("打开文件流失败: {}", e)))?
        .get()
        .map_err(|e| AppError::General(format!("打开文件流失败: {}", e)))?;

    // 解码图片
    let decoder = BitmapDecoder::CreateAsync(&stream)
        .map_err(|e| AppError::General(format!("解码图片失败: {}", e)))?
        .get()
        .map_err(|e| AppError::General(format!("解码图片失败: {}", e)))?;

    // 获取 SoftwareBitmap
    let bitmap = decoder
        .GetSoftwareBitmapAsync()
        .map_err(|e| AppError::General(format!("获取位图失败: {}", e)))?
        .get()
        .map_err(|e| AppError::General(format!("获取位图失败: {}", e)))?;

    // 创建 OCR 引擎（使用系统默认语言）
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|e| AppError::General(format!("创建 OCR 引擎失败: {}", e)))?;

    // 执行 OCR
    let result = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| AppError::General(format!("OCR 识别失败: {}", e)))?
        .get()
        .map_err(|e| AppError::General(format!("OCR 识别失败: {}", e)))?;

    // 获取识别文字
    let text = result
        .Text()
        .map_err(|e| AppError::General(format!("获取 OCR 文字失败: {}", e)))?;

    Ok(text.to_string())
}

/// 从 base64 图片数据进行 OCR（先保存为临时文件再识别）
#[cfg(windows)]
pub fn recognize_text_from_base64(image_base64: &str) -> AppResult<String> {
    use base64::{engine::general_purpose::STANDARD, Engine};

    let image_data = STANDARD
        .decode(image_base64)
        .map_err(|e| AppError::General(format!("Base64 解码失败: {}", e)))?;

    // 保存为临时文件
    let temp_dir = std::env::temp_dir();
    let temp_path = temp_dir.join("translation_master_ocr_temp.png");
    std::fs::write(&temp_path, &image_data)?;

    let result = recognize_text_from_image(
        temp_path
            .to_str()
            .ok_or_else(|| AppError::General("临时文件路径无效".to_string()))?,
    );

    // 清理临时文件
    let _ = std::fs::remove_file(&temp_path);

    result
}

#[cfg(not(windows))]
pub fn recognize_text_from_image(_image_path: &str) -> AppResult<String> {
    Err(AppError::General(
        "本地 OCR 仅支持 Windows 平台".to_string(),
    ))
}

#[cfg(not(windows))]
pub fn recognize_text_from_base64(_image_base64: &str) -> AppResult<String> {
    Err(AppError::General(
        "本地 OCR 仅支持 Windows 平台".to_string(),
    ))
}
