import { useState, useEffect, useCallback, DragEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { listen } from "@tauri-apps/api/event";
import { Upload, Copy, Check, Volume2, Square } from "lucide-react";
import { useLog } from "../contexts/LogContext";
import { SUPPORTED_LANGUAGES } from "./Settings";
import { useTts, getTtsConfig } from "../hooks/useTts";

interface DragDropEvent {
  paths: string[];
  position: { x: number; y: number };
}

export default function ImageTranslate() {
  const [imagePath, setImagePath] = useState<string | null>(null);
  const [imagePreview, setImagePreview] = useState<string | null>(null);
  const [ocrText, setOcrText] = useState("");
  const [translatedText, setTranslatedText] = useState("");
  const [targetLang, setTargetLang] = useState("zh");
  const [loading, setLoading] = useState(false);
  const [dragOver, setDragOver] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const { addLog } = useLog();
  const { playing, loading: ttsLoading, speak, stop } = useTts();

  useEffect(() => {
    loadDefaultLang();
  }, []);

  const loadDefaultLang = async () => {
    try {
      const config = await invoke<{ default_target_lang: string }>("get_config");
      setTargetLang(config.default_target_lang);
    } catch {}
  };

  // Tauri v2 拖拽事件监听
  useEffect(() => {
    const unlisten = listen<DragDropEvent>("tauri://drag-drop", async (event) => {
      const paths = event.payload.paths;
      if (paths && paths.length > 0) {
        const filePath = paths[0];
        const ext = filePath.toLowerCase().split(".").pop();
        const validExts = ["png", "jpg", "jpeg", "bmp", "webp", "gif"];
        
        if (ext && validExts.includes(ext)) {
          await loadImagePreview(filePath);
        } else {
          setError("不支持的图片格式，请使用 PNG, JPG, BMP, WebP, GIF");
        }
      }
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  const handleCopy = async () => {
    if (!translatedText) return;
    await navigator.clipboard.writeText(translatedText);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  const loadImagePreview = async (path: string) => {
    try {
      setError(null);
      const base64 = await invoke<string>("read_image_base64", { path });
      setImagePath(path);
      setImagePreview(`data:image/png;base64,${base64}`);
    } catch (err) {
      setError(`加载图片失败: ${err}`);
      console.error("加载图片失败:", err);
    }
  };

  const handleSelectImage = async () => {
    try {
      setError(null);
      const selected = await open({
        multiple: false,
        filters: [
          {
            name: "图片",
            extensions: ["png", "jpg", "jpeg", "bmp", "webp", "gif"],
          },
        ],
      });
      if (selected) {
        // Tauri v2 open() 返回 string | string[] | null
        const path = Array.isArray(selected) ? selected[0] : selected;
        if (path) {
          await loadImagePreview(path);
        }
      }
    } catch (err) {
      setError(`选择图片失败: ${err}`);
      console.error("选择图片失败:", err);
    }
  };

  const handleDragOver = useCallback((e: DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    e.stopPropagation();
    setDragOver(true);
  }, []);

  const handleDragLeave = useCallback((e: DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    e.stopPropagation();
    setDragOver(false);
  }, []);

  const handleDrop = useCallback(async (e: DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    e.stopPropagation();
    setDragOver(false);

    const files = e.dataTransfer?.files;
    if (files && files.length > 0) {
      const file = files[0];
      const validExts = [".png", ".jpg", ".jpeg", ".bmp", ".webp", ".gif"];
      const fileName = file.name.toLowerCase();
      const isValid = validExts.some((ext) => fileName.endsWith(ext));

      if (!isValid) {
        setError("不支持的图片格式，请使用 PNG, JPG, BMP, WebP, GIF");
        return;
      }

      // 在 Tauri 中，拖拽的文件可以通过 webview 的 file path 获取
      // 使用 FileReader 读取为 base64 直接预览
      const reader = new FileReader();
      reader.onload = (event) => {
        const result = event.target?.result as string;
        setImagePreview(result);
        // 拖拽的文件没有本地路径可用于后端，需要通过 base64 传递
        // 将 base64 数据暂存，后续翻译时直接使用
        setImagePath(null); // 标记为拖拽模式
        setError(null);
      };
      reader.onerror = () => {
        setError("读取图片文件失败");
      };
      reader.readAsDataURL(file);
    }
  }, []);

  const handleTranslate = async () => {
    if (!imagePath && !imagePreview) return;
    setLoading(true);
    setOcrText("");
    setTranslatedText("");
    setError(null);
    addLog("开始图片OCR翻译...", "info");
    try {
      if (imagePath) {
        const result = await invoke<{ ocr_text: string; translated_text: string }>(
          "vision_translate",
          { path: imagePath, targetLang }
        );
        setOcrText(result.ocr_text);
        setTranslatedText(result.translated_text);
        addLog("图片翻译完成", "info");

        const ttsConfig = await getTtsConfig();
        if (ttsConfig?.enabled && ttsConfig.auto_play && result.translated_text && !result.translated_text.startsWith("翻译失败")) {
          await speak(result.translated_text, targetLang);
        }
      } else if (imagePreview) {
        const base64Match = imagePreview.match(/^data:image\/[^;]+;base64,(.+)$/);
        if (base64Match) {
          const result = await invoke<{ ocr_text: string; translated_text: string }>(
            "vision_translate_base64",
            { imageBase64: base64Match[1], targetLang }
          );
          setOcrText(result.ocr_text);
          setTranslatedText(result.translated_text);
          addLog("图片翻译完成", "info");

          const ttsConfig = await getTtsConfig();
          if (ttsConfig?.enabled && ttsConfig.auto_play && result.translated_text && !result.translated_text.startsWith("翻译失败")) {
            await speak(result.translated_text, targetLang);
          }
        } else {
          setError("图片数据格式错误");
          addLog("图片数据格式错误", "error");
        }
      }
    } catch (err) {
      const errMsg = `翻译失败: ${err}`;
      setError(errMsg);
      setTranslatedText(errMsg);
      addLog(errMsg, "error");
    } finally {
      setLoading(false);
    }
  };

  return (
    <div>
      <div className="controls-bar">
        <span style={{ color: "var(--text-secondary)", fontSize: 13 }}>
          目标语言:
        </span>
        <select
          className="select-control"
          value={targetLang}
          onChange={(e) => setTargetLang(e.target.value)}
        >
          {SUPPORTED_LANGUAGES.map((l) => (
            <option key={l.value} value={l.value}>
              {l.label}
            </option>
          ))}
        </select>
        <button
          className="btn btn-primary"
          onClick={handleTranslate}
          disabled={loading || (!imagePath && !imagePreview)}
        >
          {loading ? <span className="loading-spinner" /> : "识别并翻译"}
        </button>
      </div>

      {error && (
        <div className="error-banner">{error}</div>
      )}

      <div className="translate-container">
        <div className="translate-panel">
          <div className="panel-header">图片</div>
          <div className="panel-body">
            {imagePreview ? (
              <div style={{ textAlign: "center" }}>
                <img
                  src={imagePreview}
                  alt="preview"
                  className="dropzone-preview"
                  onClick={handleSelectImage}
                  style={{ cursor: "pointer" }}
                />
                <div
                  style={{
                    fontSize: 12,
                    color: "var(--text-secondary)",
                    marginTop: 8,
                  }}
                >
                  点击图片重新选择
                </div>
              </div>
            ) : (
              <div
                className={`dropzone ${dragOver ? "dropzone-active" : ""}`}
                onClick={handleSelectImage}
                onDragOver={handleDragOver}
                onDragLeave={handleDragLeave}
                onDrop={handleDrop}
              >
                <Upload size={40} />
                <div>点击选择图片或拖拽图片到此处</div>
                <div style={{ fontSize: 12 }}>
                  支持 PNG, JPG, BMP, WebP, GIF
                </div>
              </div>
            )}
            {ocrText && (
              <div style={{ marginTop: 16 }}>
                <div className="result-label">识别文字</div>
                <div className="result-block">{ocrText}</div>
              </div>
            )}
          </div>
        </div>
        <div className="translate-panel">
          <div className="panel-header">
            翻译结果
            {translatedText && !translatedText.startsWith("翻译失败") && (
              <div style={{ display: "flex", gap: 4 }}>
                <button
                  className={`tts-btn ${playing ? "playing" : ""}`}
                  onClick={() => playing ? stop() : speak(translatedText, targetLang)}
                  disabled={ttsLoading}
                  title={playing ? "停止播放" : "播放语音"}
                >
                  {ttsLoading ? (
                    <span className="loading-spinner" style={{ width: 14, height: 14 }} />
                  ) : playing ? (
                    <Square size={14} />
                  ) : (
                    <Volume2 size={14} />
                  )}
                </button>
                <button
                  className="copy-btn"
                  onClick={handleCopy}
                  title="复制译文"
                >
                  {copied ? <Check size={14} /> : <Copy size={14} />}
                </button>
              </div>
            )}
          </div>
          <div className="panel-body">
            <div className="result-block" style={{ minHeight: 200 }}>
              {translatedText || "翻译结果将显示在这里..."}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
