import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { RefreshCw, Download, Loader2 } from "lucide-react";
import { PillSwitch } from "../components/PillSwitch";

interface ProviderConfig {
  name: string;
  api_key: string;
  base_url: string;
  model: string;
  enabled: boolean;
}

interface SpeechApiConfig {
  enabled: boolean;
  base_url: string;
  api_key: string;
  model: string;
}

interface TtsConfig {
  enabled: boolean;
  auto_play: boolean;
  rate: number;
  volume: number;
  voice_gender: string;
  voice_name: string;
  output_device_id: string;
}

interface AudioOutputDevice {
  name: string;
  id: number;
  is_default: boolean;
}

interface AppConfig {
  providers: ProviderConfig[];
  default_provider: string;
  default_target_lang: string;
  speech_api: SpeechApiConfig;
  tts_config: TtsConfig;
}

const LANGUAGES = [
  { value: "zh", label: "中文" },
  { value: "en", label: "英语" },
  { value: "ja", label: "日语" },
  { value: "ko", label: "韩语" },
  { value: "fr", label: "法语" },
  { value: "de", label: "德语" },
  { value: "es", label: "西班牙语" },
  { value: "ru", label: "俄语" },
  { value: "ar", label: "阿拉伯语" },
  { value: "it", label: "意大利语" },
  { value: "pt", label: "葡萄牙语" },
  { value: "vi", label: "越南语" },
  { value: "th", label: "泰语" },
  { value: "id", label: "印尼语" },
  { value: "ms", label: "马来语" },
  { value: "hi", label: "印地语" },
  { value: "uk", label: "乌克兰语" },
  { value: "pl", label: "波兰语" },
  { value: "nl", label: "荷兰语" },
  { value: "sv", label: "瑞典语" },
];

export const SUPPORTED_LANGUAGES = LANGUAGES;

const VOICE_OPTIONS = [
  { value: "", label: "自动选择" },
  { value: "zh-CN-XiaoxiaoNeural", label: "中文 - 晓晓 (女声)" },
  { value: "zh-CN-XiaoyiNeural", label: "中文 - 晓伊 (女声)" },
  { value: "zh-CN-YunxiNeural", label: "中文 - 云希 (男声)" },
  { value: "zh-CN-YunyangNeural", label: "中文 - 云扬 (男声)" },
  { value: "en-US-AvaMultilingualNeural", label: "英语 - Ava (女声)" },
  { value: "en-US-AndrewMultilingualNeural", label: "英语 - Andrew (男声)" },
  { value: "en-US-EmmaMultilingualNeural", label: "英语 - Emma (女声)" },
  { value: "en-US-RyanMultilingualNeural", label: "英语 - Ryan (男声)" },
  { value: "ja-JP-NanamiNeural", label: "日语 -  Nanami (女声)" },
  { value: "ja-JP-KeitaNeural", label: "日语 - Keita (男声)" },
  { value: "ko-KR-SunHiNeural", label: "韩语 - SunHi (女声)" },
  { value: "ko-KR-InJoonNeural", label: "韩语 - InJoon (男声)" },
  { value: "fr-FR-VivienneMultilingualNeural", label: "法语 - Vivienne (女声)" },
  { value: "fr-FR-HenriNeural", label: "法语 - Henri (男声)" },
  { value: "de-DE-SeraphinaMultilingualNeural", label: "德语 - Seraphina (女声)" },
  { value: "de-DE-FlorianNeural", label: "德语 - Florian (男声)" },
  { value: "es-ES-ElviraNeural", label: "西班牙语 - Elvira (女声)" },
  { value: "es-ES-AlvaroNeural", label: "西班牙语 - Alvaro (男声)" },
  { value: "ru-RU-SvetlanaNeural", label: "俄语 - Svetlana (女声)" },
  { value: "ru-RU-DmitryNeural", label: "俄语 - Dmitry (男声)" },
  { value: "ar-EG-SalmaNeural", label: "阿拉伯语 - Salma (女声)" },
  { value: "ar-EG-ShakirNeural", label: "阿拉伯语 - Shakir (男声)" },
];

const DEFAULT_SPEECH_API: SpeechApiConfig = {
  enabled: false,
  base_url: "https://api.siliconflow.cn/v1",
  api_key: "",
  model: "FunAudioLLM/SenseVoiceSmall",
};

const DEFAULT_TTS_CONFIG: TtsConfig = {
  enabled: true,
  auto_play: false,
  rate: 0,
  volume: 100,
  voice_gender: "female",
  voice_name: "",
  output_device_id: "",
};

interface DriverInstallProgress {
  stage: string;
  message: string;
  percent: number;
}

const DEFAULT_PROVIDERS: ProviderConfig[] = [
  {
    name: "API 1",
    api_key: "",
    base_url: "https://api.openai.com/v1",
    model: "gpt-4o",
    enabled: true,
  },
  {
    name: "API 2",
    api_key: "",
    base_url: "https://api.deepseek.com",
    model: "deepseek-chat",
    enabled: false,
  },
];

export default function Settings() {
  const [config, setConfig] = useState<AppConfig>({
    providers: DEFAULT_PROVIDERS,
    default_provider: "API 1",
    default_target_lang: "zh",
    speech_api: DEFAULT_SPEECH_API,
    tts_config: DEFAULT_TTS_CONFIG,
  });
  const [saving, setSaving] = useState(false);
  const [message, setMessage] = useState("");
  const [outputDevices, setOutputDevices] = useState<AudioOutputDevice[]>([]);
  const [loadingDevices, setLoadingDevices] = useState(false);
  const [vbCableInstalled, setVbCableInstalled] = useState(false);
  const [installProgress, setInstallProgress] = useState<DriverInstallProgress | null>(null);
  const [isInstalling, setIsInstalling] = useState(false);

  useEffect(() => {
    loadConfig();
    loadOutputDevices();
    checkVbCableStatus();
    setupInstallProgressListener();
  }, []);

  const checkVbCableStatus = async () => {
    try {
      const installed = await invoke<boolean>("check_vb_cable_installed");
      setVbCableInstalled(installed);
    } catch {
      setVbCableInstalled(false);
    }
  };

  const setupInstallProgressListener = () => {
    const unlisten = listen<DriverInstallProgress>("driver-install-progress", (event) => {
      setInstallProgress(event.payload);
      if (event.payload.stage === "completed" || event.payload.stage === "failed") {
        setTimeout(() => {
          setIsInstalling(false);
          setInstallProgress(null);
          checkVbCableStatus();
          loadOutputDevices();
        }, 2000);
      }
    });
    return () => {
      unlisten.then(fn => fn());
    };
  };

  const handleInstallDriver = async () => {
    if (isInstalling) return;
    setInstallProgress({ stage: "starting", message: "准备安装...", percent: 0 });
    try {
      await invoke("install_vb_cable_driver");
    } catch (err) {
      console.error("Install driver failed:", err);
      setIsInstalling(false);
      setInstallProgress(null);
    }
  };

  const loadOutputDevices = async () => {
    setLoadingDevices(true);
    try {
      const devices = await invoke<AudioOutputDevice[]>("list_audio_output_devices");
      setOutputDevices(devices);
    } catch (err) {
      console.error("Failed to load devices:", err);
    } finally {
      setLoadingDevices(false);
    }
  };

  const loadConfig = async () => {
    try {
      const saved = await invoke<AppConfig>("get_config");
      if (!saved.speech_api) {
        saved.speech_api = DEFAULT_SPEECH_API;
      }
      if (!saved.tts_config) {
        saved.tts_config = DEFAULT_TTS_CONFIG;
      }
      setConfig(saved);
    } catch {
      // 使用默认配置
    }
  };

  const updateTtsConfig = (
    field: keyof TtsConfig,
    value: string | number | boolean | null
  ) => {
    setConfig({
      ...config,
      tts_config: { ...config.tts_config, [field]: value },
    });
  };

  const handleSave = async () => {
    setSaving(true);
    setMessage("");
    try {
      await invoke("save_config", { config });
      setMessage("保存成功");
    } catch (err) {
      setMessage(`保存失败: ${err}`);
    } finally {
      setSaving(false);
      setTimeout(() => setMessage(""), 3000);
    }
  };

  return (
    <div className="settings-page">
      <h2>设置</h2>

      {/* API 配置区域 */}
      <div className="settings-section">
        <h3>翻译 API</h3>
        <div className="section-desc">
          配置翻译服务 API，支持 OpenAI、DeepSeek 等兼容 OpenAI API 的服务
        </div>

        {config.providers.map((provider, index) => (
          <div key={provider.name} className="provider-config">
            <div className="provider-header">
              <span className="provider-title">{provider.name}</span>
              <PillSwitch
                checked={provider.enabled}
                onChange={(checked) => {
                  const newProviders = [...config.providers];
                  newProviders[index].enabled = checked;
                  setConfig({ ...config, providers: newProviders });
                }}
              />
            </div>
            <div className="provider-fields">
              <div className="provider-field">
                <span className="field-label">名称</span>
                <input
                  type="text"
                  className="text-input"
                  value={provider.name}
                  onChange={(e) => {
                    const newProviders = [...config.providers];
                    newProviders[index].name = e.target.value;
                    setConfig({ ...config, providers: newProviders });
                  }}
                />
              </div>
              <div className="provider-field">
                <span className="field-label">Model</span>
                <input
                  type="text"
                  className="text-input"
                  value={provider.model}
                  onChange={(e) => {
                    const newProviders = [...config.providers];
                    newProviders[index].model = e.target.value;
                    setConfig({ ...config, providers: newProviders });
                  }}
                />
              </div>
              <div className="provider-field-long">
                <span className="field-label">API Key</span>
                <input
                  type="password"
                  className="text-input"
                  value={provider.api_key}
                  onChange={(e) => {
                    const newProviders = [...config.providers];
                    newProviders[index].api_key = e.target.value;
                    setConfig({ ...config, providers: newProviders });
                  }}
                  placeholder="sk-..."
                />
              </div>
              <div className="provider-field-long">
                <span className="field-label">Base URL</span>
                <input
                  type="text"
                  className="text-input"
                  value={provider.base_url}
                  onChange={(e) => {
                    const newProviders = [...config.providers];
                    newProviders[index].base_url = e.target.value;
                    setConfig({ ...config, providers: newProviders });
                  }}
                  placeholder="https://api.openai.com/v1"
                />
              </div>
            </div>
          </div>
        ))}

        <div className="setting-row">
          <span className="setting-label">默认翻译服务</span>
          <select
            className="select-control"
            value={config.default_provider}
            onChange={(e) => setConfig({ ...config, default_provider: e.target.value })}
          >
            {config.providers.filter(p => p.enabled).map((p) => (
              <option key={p.name} value={p.name}>{p.name}</option>
            ))}
          </select>
        </div>

        <div className="setting-row">
          <span className="setting-label">目标语言</span>
          <select
            className="select-control"
            value={config.default_target_lang}
            onChange={(e) => setConfig({ ...config, default_target_lang: e.target.value })}
          >
            {LANGUAGES.map((lang) => (
              <option key={lang.value} value={lang.value}>{lang.label}</option>
            ))}
          </select>
        </div>
      </div>

      {/* 语音识别 API */}
      <div className="settings-section">
        <h3>语音识别 API</h3>
        <div className="section-desc">
          配置语音识别服务，用于实时语音翻译
        </div>
        <div className="setting-row">
          <span className="field-label">Base URL</span>
          <input
            type="text"
            className="text-input"
            value={config.speech_api.base_url}
            onChange={(e) => setConfig({
              ...config,
              speech_api: { ...config.speech_api, base_url: e.target.value }
            })}
          />
        </div>
        <div className="setting-row">
          <span className="field-label">API Key</span>
          <input
            type="password"
            className="text-input"
            value={config.speech_api.api_key}
            onChange={(e) => setConfig({
              ...config,
              speech_api: { ...config.speech_api, api_key: e.target.value }
            })}
          />
        </div>
        <div className="setting-row">
          <span className="field-label">Model</span>
          <input
            type="text"
            className="text-input"
            value={config.speech_api.model}
            onChange={(e) => setConfig({
              ...config,
              speech_api: { ...config.speech_api, model: e.target.value }
            })}
          />
        </div>
      </div>

      {/* TTS 配置区域 */}
      <div className="settings-section">
        <h3>
          <span>语音合成 (TTS)</span>
          <label className="setting-label" style={{ minWidth: 0, display: "flex", alignItems: "center", gap: 6 }}>
            <PillSwitch
              checked={config.tts_config.enabled}
              onChange={(checked) => updateTtsConfig("enabled", checked)}
            />
            启用
          </label>
        </h3>
        <div className="section-desc">
          配置语音输出设置，支持 edge-tts 语音合成
        </div>
        <div className="setting-row">
          <span className="setting-label">翻译后自动播放</span>
          <PillSwitch
            checked={config.tts_config.auto_play}
            onChange={(checked) => updateTtsConfig("auto_play", checked)}
            disabled={!config.tts_config.enabled}
          />
        </div>
        <div className="setting-row">
          <span className="setting-label">音频输出设备</span>
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <select
              className="select-control"
              value={config.tts_config.output_device_id}
              onChange={(e) => updateTtsConfig("output_device_id", e.target.value)}
              disabled={!config.tts_config.enabled || loadingDevices}
            >
              <option value="">默认设备 (系统设置)</option>
              {outputDevices.map((device) => (
                <option key={device.id} value={device.id}>
                  {device.name} {device.is_default ? "(默认)" : ""}
                </option>
              ))}
            </select>
            <button
              className="btn btn-secondary"
              onClick={loadOutputDevices}
              disabled={loadingDevices || !config.tts_config.enabled}
              title="刷新设备列表"
            >
              <RefreshCw size={14} className={loadingDevices ? "spinning" : ""} />
            </button>
          </div>
        </div>
        <div className="setting-row">
          <span className="setting-label">虚拟设备输出</span>
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <PillSwitch
              checked={config.tts_config.output_device_id !== "" && outputDevices.some(d => d.id.toString() === config.tts_config.output_device_id)}
              onChange={async (enabled) => {
                if (!config.tts_config.enabled) return;
                
                if (enabled) {
                  const isInstalled = await invoke<boolean>("check_vb_cable_installed");
                  if (!isInstalled) {
                    alert("VB-CABLE 驱动未安装，请先点击下方的\"安装驱动\"按钮安装驱动。\n\n安装完成后刷新页面，然后再次尝试开启。");
                    return;
                  }
                  
                  const cableDevice = outputDevices.find(d => 
                    d.name.includes("CABLE") || d.name.includes("Virtual Cable")
                  );
                  
                  if (cableDevice) {
                    updateTtsConfig("output_device_id", cableDevice.id.toString());
                  } else {
                    alert("未找到 VB-CABLE 设备，请确认驱动已正确安装。");
                    return;
                  }
                } else {
                  updateTtsConfig("output_device_id", "");
                }
              }}
              disabled={!config.tts_config.enabled}
            />
            <span style={{ fontSize: 12, color: "var(--text-secondary)" }}>
              {config.tts_config.output_device_id !== "" && outputDevices.some(d => d.id.toString() === config.tts_config.output_device_id) ? "已启用 (TTS输出到VB-CABLE)" : "输出到虚拟设备 (VB-CABLE)"}
            </span>
          </div>
        </div>
        <div className="setting-row">
          <span className="setting-label">VB-CABLE 驱动</span>
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <span style={{ 
              fontSize: 12, 
              color: vbCableInstalled ? "#2ecc71" : "#e74c3c",
              fontWeight: 500
            }}>
              {vbCableInstalled ? "已安装" : "未安装"}
            </span>
            {isInstalling || installProgress ? (
              <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                <Loader2 size={14} className="spinning" style={{ color: "var(--accent)" }} />
                <span style={{ fontSize: 11, color: "var(--text-secondary)", minWidth: 80 }}>
                  {installProgress?.message}
                </span>
              </div>
            ) : (
              <button
                className="btn btn-secondary"
                onClick={handleInstallDriver}
                disabled={isInstalling}
                title="点击打开安装程序，可选择安装或卸载"
                style={{ padding: "6px 12px", fontSize: 12 }}
              >
                <Download size={12} style={{ marginRight: 4 }} />
                {vbCableInstalled ? "卸载驱动" : "安装驱动"}
              </button>
            )}
          </div>
        </div>
        {installProgress && (
          <div style={{ marginBottom: 12 }}>
            <div style={{ 
              height: 4, 
              background: "var(--bg-tertiary)", 
              borderRadius: 2,
              overflow: "hidden"
            }}>
              <div style={{ 
                height: "100%", 
                width: `${installProgress.percent}%`,
                background: installProgress.stage === "failed" ? "#e74c3c" : "var(--accent)",
                transition: "width 0.3s ease"
              }} />
            </div>
          </div>
        )}
        <div className="setting-row">
          <span className="setting-label">语音性别</span>
          <select
            className="select-control"
            value={config.tts_config.voice_gender}
            onChange={(e) => updateTtsConfig("voice_gender", e.target.value)}
            disabled={!config.tts_config.enabled}
          >
            <option value="female">女声</option>
            <option value="male">男声</option>
          </select>
        </div>
        <div className="setting-row">
          <span className="setting-label">语音音色</span>
          <select
            className="select-control"
            value={config.tts_config.voice_name}
            onChange={(e) => updateTtsConfig("voice_name", e.target.value)}
            disabled={!config.tts_config.enabled}
          >
            {VOICE_OPTIONS.map((voice) => (
              <option key={voice.value} value={voice.value}>
                {voice.label}
              </option>
            ))}
          </select>
        </div>
      </div>

      <div className="settings-actions">
        <button className="btn btn-primary" onClick={handleSave} disabled={saving}>
          {saving ? "保存中..." : "保存设置"}
        </button>
        {message && (
          <span className={`settings-message ${message.includes("失败") ? "error" : "success"}`}>
            {message}
          </span>
        )}
      </div>
    </div>
  );
}