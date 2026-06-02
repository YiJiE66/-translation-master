import { useState, useCallback, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useLog } from "../contexts/LogContext";

interface TtsConfig {
  enabled: boolean;
  auto_play: boolean;
  rate: number;
  volume: number;
  voice_gender: string;
  voice_name: string;
  output_device_id: string;
}

interface UseTtsReturn {
  playing: boolean;
  loading: boolean;
  speak: (text: string, lang: string) => Promise<void>;
  stop: () => Promise<void>;
}

export function useTts(): UseTtsReturn {
  const [playing, setPlaying] = useState(false);
  const [loading, setLoading] = useState(false);
  const [config, setConfig] = useState<TtsConfig | null>(null);
  const [outputDevices, setOutputDevices] = useState<{ id: number; name: string }[]>([]);
  const { addLog } = useLog();

  useEffect(() => {
    loadConfig();
    loadOutputDevices();
  }, []);

  const loadConfig = async () => {
    try {
      const cfg = await invoke<{ tts_config: TtsConfig }>("get_config");
      setConfig(cfg.tts_config);
      addLog(`TTS配置已加载: ${cfg.tts_config.enabled ? "启用" : "禁用"}`, "info", "tts");
    } catch (err) {
      addLog(`加载TTS配置失败: ${err}`, "error", "tts");
    }
  };

  const loadOutputDevices = async () => {
    try {
      const devices = await invoke<{ id: number; name: string }[]>("list_audio_output_devices");
      setOutputDevices(devices);
      addLog(`已加载 ${devices.length} 个音频输出设备`, "debug", "audio");
    } catch (err) {
      addLog(`加载音频设备失败: ${err}`, "error", "audio");
    }
  };

  const speak = useCallback(async (text: string, lang: string) => {
    if (!config?.enabled || !text) return;

    setLoading(true);
    addLog(`开始合成语音: ${text.substring(0, 30)}...`, "info", "tts");
    
    try {
      const audioData = await invoke<number[]>("synthesize_speech", {
        text,
        targetLang: lang,
      });

      let deviceIndex: number | null = null;
      let deviceName = "默认设备";
      
      if (config.output_device_id) {
        const selectedDevice = outputDevices.find(d => d.id.toString() === config.output_device_id);
        if (selectedDevice) {
          deviceIndex = selectedDevice.id;
          deviceName = selectedDevice.name;
        }
      }

      addLog(`播放设备: ${deviceName}`, "debug", "audio");

      await invoke("play_audio", {
        audioData: Array.from(new Uint8Array(audioData)),
        deviceIndex,
        volume: config.volume,
      });

      setPlaying(true);
      addLog(`语音播放开始 (音量: ${config.volume}%)`, "info", "tts");

      setTimeout(() => {
        setPlaying(false);
        addLog(`语音播放完成`, "info", "tts");
      }, 8000);
    } catch (err) {
      addLog(`TTS播放失败: ${err}`, "error", "tts");
    } finally {
      setLoading(false);
    }
  }, [config, outputDevices, addLog]);

  const stop = useCallback(async () => {
    try {
      await invoke("stop_audio");
      addLog("已停止语音播放", "info", "tts");
    } catch (err) {
      addLog(`停止播放失败: ${err}`, "warn", "tts");
    }
    setPlaying(false);
  }, [addLog]);

  return { playing, loading, speak, stop };
}

export async function getTtsConfig(): Promise<TtsConfig | null> {
  try {
    const cfg = await invoke<{ tts_config: TtsConfig }>("get_config");
    return cfg.tts_config;
  } catch {
    return null;
  }
}