use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DownloadStatus {
    Queued,
    Scheduled,
    Downloading,
    Paused,
    Done,
    Failed,
    Cancelled,
}

impl fmt::Display for DownloadStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Queued => "Queued",
            Self::Scheduled => "Scheduled",
            Self::Downloading => "Downloading",
            Self::Paused => "Paused",
            Self::Done => "Done",
            Self::Failed => "Failed",
            Self::Cancelled => "Cancelled",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DownloadEngine {
    Aria2c,
    Ytdlp,
    #[serde(rename = "chrome_native")]
    ChromeNative,
    Camoufox,
    #[serde(rename = "browser_fetch")]
    BrowserFetch,
    #[serde(rename = "debugger_capture")]
    DebuggerCapture,
    #[serde(rename = "webgl_capture")]
    WebGLCapture,
}

impl fmt::Display for DownloadEngine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Aria2c => "aria2c",
            Self::Ytdlp => "yt-dlp",
            Self::ChromeNative => "chrome_native",
            Self::Camoufox => "camoufox",
            Self::BrowserFetch => "browser_fetch",
            Self::DebuggerCapture => "debugger_capture",
            Self::WebGLCapture => "webgl_capture",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Download {
    pub id: Uuid,
    pub url: String,
    pub filename: Option<String>,
    pub size: Option<u64>,
    pub downloaded: u64,
    pub status: DownloadStatus,
    pub category: Option<String>,
    pub folder: String,
    pub resumable: bool,
    pub connections: u32,
    pub engine: DownloadEngine,
    pub format: Option<String>,
    pub mime_type: Option<String>,
    pub cookies: Option<String>,
    pub netscape_cookies: Option<String>,
    pub user_agent: Option<String>,
    pub error: Option<String>,
    pub added_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub last_tried_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub write_subs: bool,
    #[serde(default)]
    pub embed_thumbnail: bool,
    #[serde(default)]
    pub embed_chapters: bool,
    #[serde(default)]
    pub ghost_mode: bool,
    #[serde(default)]
    pub live_support: bool,
    #[serde(default)]
    pub live_from_start: bool,
    #[serde(default)]
    pub compress_video: bool,
    #[serde(default)]
    pub download_playlist: bool,
    #[serde(default)]
    pub referer: Option<String>,
    #[serde(default)]
    pub write_description: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadView {
    #[serde(flatten)]
    pub download: Download,

    pub rate_bytes: u64,
    pub eta_secs: Option<u64>,
    pub percent: u8,
}

impl DownloadView {
    pub fn new(mut download: Download, rate_bytes: u64, eta_secs: Option<u64>) -> Self {
        let mut percent = 0;
        if download.status == DownloadStatus::Done {
            percent = 100;
        } else if let Some(size) = download.size.filter(|&s| s > 0) {
            percent = ((download.downloaded as f64 / size as f64) * 100.0).min(100.0) as u8;
        }
        // Views cross RPC boundaries to clients; cookie material stays in the daemon.
        download.cookies = None;
        download.netscape_cookies = None;
        Self {
            download,
            rate_bytes,
            eta_secs,
            percent,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_download() -> Download {
        Download {
            id: Uuid::new_v4(),
            url: "https://example.com/file.zip".to_string(),
            filename: Some("file.zip".to_string()),
            size: Some(100),
            downloaded: 50,
            status: DownloadStatus::Downloading,
            category: None,
            folder: "/tmp/downloads".to_string(),
            resumable: true,
            connections: 8,
            engine: DownloadEngine::Aria2c,
            format: None,
            mime_type: None,
            cookies: Some("session=secret-cookie-value".to_string()),
            netscape_cookies: Some("secret-netscape-value".to_string()),
            user_agent: None,
            error: None,
            added_at: Utc::now(),
            completed_at: None,
            last_tried_at: None,
            write_subs: false,
            embed_thumbnail: false,
            embed_chapters: false,
            ghost_mode: false,
            live_support: false,
            live_from_start: false,
            compress_video: false,
            download_playlist: false,
            referer: None,
            write_description: false,
        }
    }

    #[test]
    fn download_view_redacts_cookies() {
        let view = DownloadView::new(sample_download(), 0, None);
        assert_eq!(view.download.cookies, None);
        assert_eq!(view.download.netscape_cookies, None);
        let json = serde_json::to_string(&view).unwrap();
        assert!(!json.contains("secret-cookie-value"));
        assert!(!json.contains("secret-netscape-value"));
    }

    #[test]
    fn status_wire_names_and_display() {
        let cases = [
            (DownloadStatus::Queued, "queued", "Queued"),
            (DownloadStatus::Scheduled, "scheduled", "Scheduled"),
            (DownloadStatus::Downloading, "downloading", "Downloading"),
            (DownloadStatus::Paused, "paused", "Paused"),
            (DownloadStatus::Done, "done", "Done"),
            (DownloadStatus::Failed, "failed", "Failed"),
            (DownloadStatus::Cancelled, "cancelled", "Cancelled"),
        ];
        for (status, wire, shown) in cases {
            let json = serde_json::to_value(&status).unwrap();
            assert_eq!(json, serde_json::Value::from(wire));
            assert_eq!(
                serde_json::from_value::<DownloadStatus>(json).unwrap(),
                status
            );
            assert_eq!(status.to_string(), shown);
        }
        assert!(serde_json::from_str::<DownloadStatus>("\"Done\"").is_err());
    }

    #[test]
    fn engine_wire_names_and_display() {
        let cases = [
            (DownloadEngine::Aria2c, "aria2c", "aria2c"),
            (DownloadEngine::Ytdlp, "ytdlp", "yt-dlp"),
            (
                DownloadEngine::ChromeNative,
                "chrome_native",
                "chrome_native",
            ),
            (DownloadEngine::Camoufox, "camoufox", "camoufox"),
            (
                DownloadEngine::BrowserFetch,
                "browser_fetch",
                "browser_fetch",
            ),
            (
                DownloadEngine::DebuggerCapture,
                "debugger_capture",
                "debugger_capture",
            ),
            (
                DownloadEngine::WebGLCapture,
                "webgl_capture",
                "webgl_capture",
            ),
        ];
        for (engine, wire, shown) in cases {
            let json = serde_json::to_value(engine).unwrap();
            assert_eq!(json, serde_json::Value::from(wire));
            assert_eq!(
                serde_json::from_value::<DownloadEngine>(json).unwrap(),
                engine
            );
            assert_eq!(engine.to_string(), shown);
        }
        // Display uses "yt-dlp", but that is not a wire name.
        assert!(serde_json::from_str::<DownloadEngine>("\"yt-dlp\"").is_err());
    }

    #[test]
    fn download_round_trips_with_unset_optional_fields() {
        let mut download = sample_download();
        download.filename = None;
        download.size = None;
        download.category = None;
        download.cookies = None;
        download.netscape_cookies = None;
        let json = serde_json::to_value(&download).unwrap();
        assert!(json["category"].is_null());
        assert!(json["size"].is_null());
        let back: Download = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(serde_json::to_value(&back).unwrap(), json);
        assert_eq!(back.category, None);
        assert_eq!(back.folder, "/tmp/downloads");
    }

    #[test]
    fn download_without_newer_flags_decodes_with_defaults() {
        // Records written before the defaulted fields existed must still load.
        let mut json = serde_json::to_value(sample_download()).unwrap();
        let obj = json.as_object_mut().unwrap();
        for key in [
            "write_subs",
            "embed_thumbnail",
            "embed_chapters",
            "ghost_mode",
            "live_support",
            "live_from_start",
            "compress_video",
            "download_playlist",
            "referer",
            "write_description",
        ] {
            assert!(obj.remove(key).is_some(), "{key} missing from sample");
        }
        let back: Download = serde_json::from_value(json).unwrap();
        assert!(!back.write_subs && !back.embed_thumbnail && !back.embed_chapters);
        assert!(!back.ghost_mode && !back.live_support && !back.live_from_start);
        assert!(!back.compress_video && !back.download_playlist && !back.write_description);
        assert_eq!(back.referer, None);
    }

    #[test]
    fn download_view_percent() {
        let view = |status, size, downloaded| {
            let mut d = sample_download();
            d.status = status;
            d.size = size;
            d.downloaded = downloaded;
            DownloadView::new(d, 0, None).percent
        };
        assert_eq!(view(DownloadStatus::Downloading, Some(100), 50), 50);
        assert_eq!(view(DownloadStatus::Downloading, Some(3), 1), 33);
        assert_eq!(view(DownloadStatus::Downloading, None, 50), 0);
        assert_eq!(view(DownloadStatus::Downloading, Some(0), 50), 0);
        assert_eq!(view(DownloadStatus::Downloading, Some(100), 250), 100);
        assert_eq!(view(DownloadStatus::Done, None, 0), 100);
    }

    #[test]
    fn download_view_round_trips_flattened() {
        let view = DownloadView::new(sample_download(), 2048, Some(5));
        let json = serde_json::to_value(&view).unwrap();
        assert!(
            json.get("download").is_none(),
            "Download fields are flattened"
        );
        assert_eq!(json["rate_bytes"], 2048);
        let back: DownloadView = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(serde_json::to_value(&back).unwrap(), json);
        assert_eq!(back.percent, 50);
        assert_eq!(back.eta_secs, Some(5));
    }
}
