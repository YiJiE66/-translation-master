import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Copy, Check, Volume2, Square } from "lucide-react";
import { useLog } from "../contexts/LogContext";
import { SUPPORTED_LANGUAGES } from "./Settings";
import { useTts, getTtsConfig } from "../hooks/useTts";

const LANGUAGES = [{ value: "auto", label: "自动检测" }, ...SUPPORTED_LANGUAGES];

export default function TextTranslate() {
  const [sourceText, setSourceText] = useState("");
  const [resultText, setResultText] = useState("");
  const [sourceLang, setSourceLang] = useState("auto");
  const [targetLang, setTargetLang] = useState("zh");
  const [loading, setLoading] = useState(false);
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

  const handleCopy = async () => {
    if (!resultText) return;
    await navigator.clipboard.writeText(resultText);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  const handleTranslate = async () => {
    if (!sourceText.trim()) return;
    setLoading(true);
    setResultText("");
    addLog(`开始翻译: ${sourceText.substring(0, 50)}...`, "info");
    try {
      const result = await invoke<string>("translate_text", {
        text: sourceText,
        sourceLang,
        targetLang,
      });
      setResultText(result);
      addLog(`翻译完成`, "info");

      const ttsConfig = await getTtsConfig();
      if (ttsConfig?.enabled && ttsConfig.auto_play && result && !result.startsWith("翻译失败")) {
        await speak(result, targetLang);
      }
    } catch (err) {
      const errMsg = `翻译失败: ${err}`;
      setResultText(errMsg);
      addLog(errMsg, "error");
    } finally {
      setLoading(false);
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      handleTranslate();
    }
  };

  return (
    <div>
      <div className="controls-bar">
        <select
          className="select-control"
          value={sourceLang}
          onChange={(e) => setSourceLang(e.target.value)}
        >
          {LANGUAGES.map((l) => (
            <option key={l.value} value={l.value}>
              {l.label}
            </option>
          ))}
        </select>
        <span style={{ color: "var(--text-secondary)" }}>→</span>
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
          disabled={loading || !sourceText.trim()}
        >
          {loading ? <span className="loading-spinner" /> : "翻译 (Ctrl+Enter)"}
        </button>
      </div>

      <div className="translate-container">
        <div className="translate-panel">
          <div className="panel-header">原文</div>
          <div className="panel-body">
            <textarea
              value={sourceText}
              onChange={(e) => setSourceText(e.target.value)}
              onKeyDown={handleKeyDown}
              placeholder="输入要翻译的文本... (Ctrl+Enter 翻译)"
              style={{ height: "100%" }}
            />
          </div>
        </div>
        <div className="translate-panel">
          <div className="panel-header">
            译文
            {resultText && !resultText.startsWith("翻译失败") && (
              <div style={{ display: "flex", gap: 4 }}>
                <button
                  className={`tts-btn ${playing ? "playing" : ""}`}
                  onClick={() => playing ? stop() : speak(resultText, targetLang)}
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
                <button className="copy-btn" onClick={handleCopy} title="复制译文">
                  {copied ? <Check size={14} /> : <Copy size={14} />}
                </button>
              </div>
            )}
          </div>
          <div className="panel-body">
            <textarea
              value={resultText}
              readOnly
              placeholder="翻译结果..."
              style={{ height: "100%" }}
            />
          </div>
        </div>
      </div>
    </div>
  );
}