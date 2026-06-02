import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Mic, Square, RefreshCw, Copy, Check, Monitor, Volume2 } from "lucide-react";
import { useLog } from "../contexts/LogContext";
import { SUPPORTED_LANGUAGES } from "./Settings";
import { useTts, getTtsConfig } from "../hooks/useTts";

interface AudioDevice {
  name: string;
  is_input: boolean;
  is_default: boolean;
  source_type: "Microphone" | "DesktopAudio";
}

type SourceType = "microphone" | "desktop";

export default function VoiceTranslate() {
  const [recording, setRecording] = useState(false);
  const [recognizedText, setRecognizedText] = useState("");
  const [translatedText, setTranslatedText] = useState("");
  const [targetLang, setTargetLang] = useState("zh");
  const [loading, setLoading] = useState(false);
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

  const [sourceType, setSourceType] = useState<SourceType>("microphone");
  const [filteredDevices, setFilteredDevices] = useState<AudioDevice[]>([]);
  const [selectedDevice, setSelectedDevice] = useState<string>("");
  const [loadingDevices, setLoadingDevices] = useState(false);

  const handleCopy = async () => {
    if (!translatedText) return;
    await navigator.clipboard.writeText(translatedText);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  const loadDevices = async () => {
    setLoadingDevices(true);
    setError(null);
    try {
      const deviceList = await invoke<AudioDevice[]>("list_audio_devices");
      const filtered = deviceList.filter(
        (d) =>
          (sourceType === "microphone" && d.source_type === "Microphone") ||
          (sourceType === "desktop" && d.source_type === "DesktopAudio")
      );
      setFilteredDevices(filtered);
      const defaultDev = filtered.find((d) => d.is_default);
      if (defaultDev) {
        setSelectedDevice(defaultDev.name);
      } else if (filtered.length > 0) {
        setSelectedDevice(filtered[0].name);
      } else {
        setSelectedDevice("");
      }
      if (filtered.length === 0) {
        setError(
          sourceType === "microphone"
            ? "未检测到麦克风设备"
            : "未检测到桌面音频设备"
        );
      }
    } catch (err) {
      setError(`获取音频设备列表失败: ${err}`);
      console.error("获取音频设备失败:", err);
    } finally {
      setLoadingDevices(false);
    }
  };

  useEffect(() => {
    loadDevices();
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [sourceType]);

  const handleSourceTypeChange = async (type: SourceType) => {
    setSourceType(type);
    try {
      await invoke("set_audio_source_type", {
        sourceType: type === "desktop" ? "desktop" : "microphone",
      });
    } catch (err) {
      console.error("设置音源类型失败:", err);
    }
  };

  const handleToggleRecord = async () => {
    if (recording) {
      setRecording(false);
      setLoading(true);
      setError(null);
      addLog("停止录音，开始语音识别...", "info");
      try {
        const result = await invoke<{
          recognized_text: string;
          translated_text: string;
        }>("stop_recording_and_translate", { targetLang });
        setRecognizedText(result.recognized_text);
        setTranslatedText(result.translated_text);
        addLog("语音翻译完成", "info");

        const ttsConfig = await getTtsConfig();
        if (ttsConfig?.enabled && ttsConfig.auto_play && result.translated_text && !result.translated_text.startsWith("翻译失败")) {
          await speak(result.translated_text, targetLang);
        }
      } catch (err) {
        const errMsg = `翻译失败: ${err}`;
        setError(errMsg);
        setTranslatedText(errMsg);
        addLog(errMsg, "error");
      } finally {
        setLoading(false);
      }
    } else {
      setRecognizedText("");
      setTranslatedText("");
      setError(null);
      addLog(`开始录音 (${sourceType === "microphone" ? "麦克风" : "桌面音频"})`, "info");
      try {
        if (selectedDevice) {
          await invoke("start_recording_with_device", {
            deviceName: selectedDevice,
          });
        } else {
          await invoke("start_recording");
        }
        setRecording(true);
      } catch (err) {
        const errMsg = `录音启动失败: ${err}`;
        setError(errMsg);
        console.error("录音启动失败:", err);
        addLog(errMsg, "error");
      }
    }
  };

  return (
    <div>
      <div className="controls-bar">
        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <button
            className={`btn ${sourceType === "microphone" ? "btn-primary" : "btn-secondary"}`}
            onClick={() => handleSourceTypeChange("microphone")}
            disabled={recording}
            style={{ display: "flex", alignItems: "center", gap: 6 }}
          >
            <Mic size={14} />
            麦克风
          </button>
          <button
            className={`btn ${sourceType === "desktop" ? "btn-primary" : "btn-secondary"}`}
            onClick={() => handleSourceTypeChange("desktop")}
            disabled={recording}
            style={{ display: "flex", alignItems: "center", gap: 6 }}
          >
            <Monitor size={14} />
            桌面音频
          </button>
        </div>

        <span style={{ color: "var(--text-secondary)", fontSize: 13 }}>
          设备:
        </span>
        <div style={{ display: "flex", alignItems: "center", gap: 4 }}>
          <select
            className="select-control"
            value={selectedDevice}
            onChange={(e) => setSelectedDevice(e.target.value)}
            disabled={recording || loadingDevices}
            style={{ minWidth: 200 }}
          >
            {filteredDevices.length === 0 ? (
              <option value="">
                {loadingDevices ? "加载中..." : "未检测到设备"}
              </option>
            ) : (
              filteredDevices.map((device) => (
                <option key={device.name} value={device.name}>
                  {device.name}
                  {device.is_default ? " (默认)" : ""}
                </option>
              ))
            )}
          </select>
          <button
            className="btn btn-secondary"
            onClick={loadDevices}
            disabled={recording || loadingDevices}
            title="刷新设备列表"
            style={{ padding: "8px 10px" }}
          >
            <RefreshCw size={14} className={loadingDevices ? "spinning" : ""} />
          </button>
        </div>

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
      </div>

      {error && <div className="error-banner">{error}</div>}

      <div style={{ textAlign: "center", padding: "40px 0" }}>
        <button
          className={`record-btn ${recording ? "recording" : ""}`}
          onClick={handleToggleRecord}
          disabled={loading || filteredDevices.length === 0}
        >
          {loading ? (
            <span className="loading-spinner" />
          ) : recording ? (
            <Square size={32} />
          ) : (
            <Mic size={32} />
          )}
        </button>
        <div
          style={{
            color: "var(--text-secondary)",
            fontSize: 13,
            marginTop: 12,
          }}
        >
          {recording
            ? "录音中... 点击停止"
            : loading
              ? "正在识别翻译..."
                : filteredDevices.length === 0
                ? "请连接麦克风后刷新设备列表"
                : "点击开始录音"}
        </div>
      </div>

      <div className="translate-container" style={{ height: "auto" }}>
        <div className="translate-panel" style={{ minHeight: 200 }}>
          <div className="panel-header">识别文字</div>
          <div className="panel-body">
            <div className="result-block">
              {recognizedText || "语音识别结果将显示在这里..."}
            </div>
          </div>
        </div>
        <div className="translate-panel" style={{ minHeight: 200 }}>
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
                  {copied ? <Check size={18} /> : <Copy size={18} />}
                </button>
              </div>
            )}
          </div>
          <div className="panel-body">
            <div className="result-block">
              {translatedText || "翻译结果将显示在这里..."}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
