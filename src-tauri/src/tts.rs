use edge_tts_rust::{EdgeTtsClient, SpeakOptions};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TtsConfig {
    pub enabled: bool,
    pub auto_play: bool,
    pub rate: i32,
    pub volume: i32,
    pub voice_gender: String,
    pub voice_name: String,
    pub output_device_id: String,
}

impl Default for TtsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            auto_play: false,
            rate: 0,
            volume: 100,
            voice_gender: "female".to_string(),
            voice_name: String::new(),
            output_device_id: String::new(),
        }
    }
}

pub fn get_voice_for_language(lang: &str, gender: &str) -> &'static str {
    static VOICE_MAP: &[(&str, &str, &str)] = &[
        ("zh", "female", "zh-CN-XiaoxiaoNeural"),
        ("zh", "male", "zh-CN-YunxiNeural"),
        ("en", "female", "en-US-AvaMultilingualNeural"),
        ("en", "male", "en-US-AndrewMultilingualNeural"),
        ("ja", "female", "ja-JP-NanamiNeural"),
        ("ja", "male", "ja-JP-KeitaNeural"),
        ("ko", "female", "ko-KR-SunHiNeural"),
        ("ko", "male", "ko-KR-InJoonNeural"),
        ("fr", "female", "fr-FR-VivienneMultilingualNeural"),
        ("fr", "male", "fr-FR-HenriNeural"),
        ("de", "female", "de-DE-SeraphinaMultilingualNeural"),
        ("de", "male", "de-DE-FlorianNeural"),
        ("es", "female", "es-ES-ElviraNeural"),
        ("es", "male", "es-ES-AlvaroNeural"),
        ("ru", "female", "ru-RU-SvetlanaNeural"),
        ("ru", "male", "ru-RU-DmitryNeural"),
        ("ar", "female", "ar-EG-SalmaNeural"),
        ("ar", "male", "ar-EG-ShakirNeural"),
        ("it", "female", "it-IT-ElsaNeural"),
        ("it", "male", "it-IT-DiegoNeural"),
        ("pt", "female", "pt-BR-ThalitaNeural"),
        ("pt", "male", "pt-BR-AntonioNeural"),
        ("vi", "female", "vi-VN-HoaiMyNeural"),
        ("vi", "male", "vi-VN-NamMinhNeural"),
        ("th", "female", "th-TH-PremwadeeNeural"),
        ("th", "male", "th-TH-PattaraNeural"),
        ("id", "female", "id-ID-GadisNeural"),
        ("id", "male", "id-ID-ArdiNeural"),
        ("hi", "female", "hi-IN-SwaraNeural"),
        ("hi", "male", "hi-IN-MadhurNeural"),
        ("uk", "female", "uk-UA-PolinaNeural"),
        ("uk", "male", "uk-UA-OstapNeural"),
        ("pl", "female", "pl-PL-AgnieszkaNeural"),
        ("pl", "male", "pl-PL-MarekNeural"),
    ];

    let normalized_gender = if gender == "male" { "male" } else { "female" };

    for (l, g, voice) in VOICE_MAP {
        if *l == lang && *g == normalized_gender {
            return voice;
        }
    }

    if normalized_gender == "female" {
        "zh-CN-XiaoxiaoNeural"
    } else {
        "zh-CN-YunxiNeural"
    }
}

pub async fn synthesize(
    text: &str,
    voice: &str,
    rate: &str,
    volume: &str,
) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
    let client = EdgeTtsClient::new()?;

    let options = SpeakOptions {
        voice: voice.into(),
        rate: rate.into(),
        volume: volume.into(),
        ..Default::default()
    };

    let result = client.synthesize(text, options).await?;

    Ok(result.audio)
}
