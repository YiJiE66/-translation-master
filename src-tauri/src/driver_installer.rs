use std::path::PathBuf;
use futures::StreamExt;
use tokio::io::AsyncWriteExt;

const VB_CABLE_DOWNLOAD_URL: &str = "http://yj.nm.cn/app/vbc-drv.zip";
const VB_CABLE_FILE_NAME: &str = "VBCABLE_Setup_x64.exe";

pub async fn download_driver<F>(progress_callback: F) -> Result<PathBuf, String>
where
    F: Fn(u64, u64) + Send + 'static,
{
    let cache_dir = std::env::temp_dir();
    let file_path = cache_dir.join(VB_CABLE_FILE_NAME);

    if file_path.exists() {
        let _ = std::fs::remove_file(&file_path);
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| format!("创建HTTP客户端失败: {}", e))?;

    let response = client
        .get(VB_CABLE_DOWNLOAD_URL)
        .send()
        .await
        .map_err(|e| format!("下载请求失败: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("下载失败，状态码: {}", response.status()));
    }

    let total_size = response
        .content_length()
        .ok_or_else(|| "无法获取文件大小".to_string())?;

    let mut downloaded: u64 = 0;
    let mut stream = response.bytes_stream();

    let mut file = tokio::fs::File::create(&file_path)
        .await
        .map_err(|e| format!("创建文件失败: {}", e))?;

    while let Some(result) = stream.next().await {
        let chunk = result.map_err(|e| format!("下载数据错误: {}", e))?;
        file.write_all(&chunk)
            .await
            .map_err(|e| format!("写入文件失败: {}", e))?;
        downloaded += chunk.len() as u64;
        progress_callback(downloaded, total_size);
    }

    file.flush()
        .await
        .map_err(|e| format!("刷新文件失败: {}", e))?;

    Ok(file_path)
}

pub fn run_setup(extract_dir: &PathBuf) -> Result<PathBuf, String> {
    let vbc_dir = extract_dir.join("vbc-drv");
    
    if !vbc_dir.exists() {
        return Err("未找到 vbc-drv 目录".to_string());
    }
    
    let setup_exe = vbc_dir.join(VB_CABLE_FILE_NAME);
    
    if !setup_exe.exists() {
        return Err("未找到 VBCABLE_Setup_x64.exe".to_string());
    }

    std::process::Command::new("cmd.exe")
        .args(&["/C", "start", "", &setup_exe.to_string_lossy()])
        .spawn()
        .map_err(|e| format!("启动安装程序失败: {}", e))?;

    Ok(setup_exe)
}

pub async fn extract_zip(archive_path: &PathBuf) -> Result<PathBuf, String> {
    let file = std::fs::File::open(archive_path)
        .map_err(|e| format!("打开文件失败: {}", e))?;
    
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("读取ZIP失败: {}", e))?;
    
    let temp_dir = std::env::temp_dir().join("vbcable_extract");
    
    if temp_dir.exists() {
        let _ = std::fs::remove_dir_all(&temp_dir);
    }
    
    std::fs::create_dir_all(&temp_dir)
        .map_err(|e| format!("创建目录失败: {}", e))?;
    
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)
            .map_err(|e| format!("解压文件失败: {}", e))?;
        
        let outpath = temp_dir.join(file.name());
        
        if file.name().ends_with('/') {
            std::fs::create_dir_all(&outpath)
                .map_err(|e| format!("创建目录失败: {}", e))?;
        } else {
            if let Some(p) = outpath.parent() {
                std::fs::create_dir_all(p)
                    .map_err(|e| format!("创建目录失败: {}", e))?;
            }
            let mut outfile = std::fs::File::create(&outpath)
                .map_err(|e| format!("创建文件失败: {}", e))?;
            std::io::copy(&mut file, &mut outfile)
                .map_err(|e| format!("写入文件失败: {}", e))?;
        }
    }
    
    Ok(temp_dir)
}