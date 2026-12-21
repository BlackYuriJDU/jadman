use crate::types::DownloadView;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormatInfo {
    pub id: String,
    pub resolution: String,
    pub ext: String,
    pub note: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "PascalCase")]
pub enum Request {
    AddDownload {
        url: String,
        folder: Option<String>,
        priority: Option<u32>,
        cookies: Option<String>,
        category: Option<String>,
        #[serde(default)]
        mime_type: Option<String>,
        #[serde(default)]
        write_subs: Option<bool>,
        #[serde(default)]
        embed_thumbnail: Option<bool>,
        #[serde(default)]
        embed_chapters: Option<bool>,
        #[serde(default)]
        format: Option<String>,
        #[serde(default)]
        netscape_cookies: Option<String>,
        #[serde(default, alias = "userAgent")]
        user_agent: Option<String>,
        #[serde(default)]
        ghost_mode: Option<bool>,
        #[serde(default)]
        engine: Option<String>,
        #[serde(default)]
        live_support: Option<bool>,
        #[serde(default)]
        live_from_start: Option<bool>,
        #[serde(default)]
        compress_video: Option<bool>,
        #[serde(default)]
        download_playlist: Option<bool>,
        #[serde(default)]
        referer: Option<String>,
        #[serde(default)]
        write_description: Option<bool>,
        #[serde(default)]
        schedule_at: Option<String>,
    },
    GetFormats {
        url: String,
        cookies: Option<String>,
        #[serde(default)]
        netscape_cookies: Option<String>,
        #[serde(default, alias = "userAgent")]
        user_agent: Option<String>,
        #[serde(default)]
        mode: Option<String>,
        #[serde(default)]
        referer: Option<String>,
    },
    PauseDownload {
        id: Uuid,
    },
    ResumeDownload {
        id: Uuid,
    },
    StopDownload {
        id: Uuid,
    },
    SetCookiePassword {
        password: String,
    },
    DeleteDownload {
        id: Uuid,
        #[serde(default)]
        delete_file: bool,
    },
    GetQueue,
    GetDownload {
        id: Uuid,
    },
    SetSpeedLimit {
        bytes_per_sec: u64,
    },
    MoveFile {
        source: String,
        destination: String,
        daemon_id: Option<String>,
    },
    SiphonChunk {
        daemon_id: String,
        chunk_index: usize,
        is_last: bool,
        filename: String,
        total_size: u64,
        data: Vec<u8>,
    },
    StopSiphon {
        daemon_id: String,
    },
    CdmStart {
        url: String,
        license_url: String,
        headers: Option<std::collections::HashMap<String, String>>,
    },
    CdmGetKeys,
    Float,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Response {
    Queue {
        downloads: Vec<DownloadView>,
    },
    Single {
        download: Box<DownloadView>,
    },
    Formats {
        status: String,
        formats: Vec<FormatInfo>,
    },
    Ok {
        status: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<uuid::Uuid>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        folder: Option<String>,
    },
    Error {
        error: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Download, DownloadEngine, DownloadStatus};
    use chrono::{TimeZone, Utc};
    use serde_json::{Value, json};

    fn round_trip(req: &Request) -> Value {
        let value = serde_json::to_value(req).unwrap();
        let back: Request = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(&back).unwrap(), value);
        value
    }

    fn sample_view() -> DownloadView {
        let download = Download {
            id: Uuid::nil(),
            url: "https://example.com/file.zip".to_string(),
            filename: Some("file.zip".to_string()),
            size: Some(200),
            downloaded: 50,
            status: DownloadStatus::Downloading,
            category: None,
            folder: "/tmp/downloads".to_string(),
            resumable: true,
            connections: 4,
            engine: DownloadEngine::Ytdlp,
            format: None,
            mime_type: None,
            cookies: None,
            netscape_cookies: None,
            user_agent: None,
            error: None,
            added_at: Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap(),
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
        };
        DownloadView::new(download, 1024, Some(30))
    }

    #[test]
    fn request_tag_is_the_pascal_case_variant_name() {
        let id = Uuid::nil();
        let cases = [
            (Request::GetQueue, "GetQueue"),
            (Request::PauseDownload { id }, "PauseDownload"),
            (Request::ResumeDownload { id }, "ResumeDownload"),
            (Request::StopDownload { id }, "StopDownload"),
            (Request::GetDownload { id }, "GetDownload"),
            (
                Request::SetSpeedLimit {
                    bytes_per_sec: 1_000_000,
                },
                "SetSpeedLimit",
            ),
            (Request::CdmGetKeys, "CdmGetKeys"),
            (Request::Float, "Float"),
        ];
        for (req, tag) in cases {
            let value = round_trip(&req);
            assert_eq!(value["cmd"], tag, "{value}");
        }
    }

    #[test]
    fn unit_requests_decode_from_the_tag_alone() {
        for tag in ["GetQueue", "CdmGetKeys", "Float"] {
            let req: Request = serde_json::from_value(json!({ "cmd": tag })).unwrap();
            assert_eq!(serde_json::to_value(&req).unwrap(), json!({ "cmd": tag }));
        }
    }

    #[test]
    fn add_download_minimal_json_leaves_optional_fields_unset() {
        // A client that only knows the original fields sends url and nulls.
        let req: Request = serde_json::from_value(json!({
            "cmd": "AddDownload",
            "url": "https://example.com/video",
            "folder": null,
            "priority": null,
            "cookies": null,
            "category": null,
        }))
        .unwrap();
        match req {
            Request::AddDownload {
                url,
                folder,
                priority,
                category,
                mime_type,
                write_subs,
                user_agent,
                ghost_mode,
                schedule_at,
                ..
            } => {
                assert_eq!(url, "https://example.com/video");
                assert_eq!(folder, None);
                assert_eq!(priority, None);
                assert_eq!(category, None);
                assert_eq!(mime_type, None);
                assert_eq!(write_subs, None);
                assert_eq!(user_agent, None);
                assert_eq!(ghost_mode, None);
                assert_eq!(schedule_at, None);
            }
            other => panic!("decoded as {other:?}"),
        }
    }

    #[test]
    fn add_download_round_trips_every_field() {
        let req = Request::AddDownload {
            url: "https://example.com/video".to_string(),
            folder: Some("/tmp/downloads".to_string()),
            priority: Some(2),
            cookies: Some("dummy=1".to_string()),
            category: Some("Video".to_string()),
            mime_type: Some("video/mp4".to_string()),
            write_subs: Some(true),
            embed_thumbnail: Some(false),
            embed_chapters: Some(true),
            format: Some("best".to_string()),
            netscape_cookies: Some("# Netscape HTTP Cookie File".to_string()),
            user_agent: Some("test-agent/1.0".to_string()),
            ghost_mode: Some(false),
            engine: Some("yt-dlp".to_string()),
            live_support: Some(true),
            live_from_start: Some(false),
            compress_video: Some(false),
            download_playlist: Some(true),
            referer: Some("https://example.com/".to_string()),
            write_description: Some(true),
            schedule_at: Some("2026-01-02T03:04:05Z".to_string()),
        };
        let value = round_trip(&req);
        assert_eq!(value["cmd"], "AddDownload");
        assert_eq!(value["user_agent"], "test-agent/1.0");
        assert_eq!(value["priority"], 2);
    }

    #[test]
    fn user_agent_accepts_the_camel_case_alias() {
        let req: Request = serde_json::from_value(json!({
            "cmd": "GetFormats",
            "url": "https://example.com/video",
            "cookies": null,
            "userAgent": "extension-agent/2.0",
        }))
        .unwrap();
        match req {
            Request::GetFormats {
                user_agent,
                mode,
                referer,
                netscape_cookies,
                ..
            } => {
                assert_eq!(user_agent.as_deref(), Some("extension-agent/2.0"));
                assert_eq!((mode, referer, netscape_cookies), (None, None, None));
            }
            other => panic!("decoded as {other:?}"),
        }
    }

    #[test]
    fn delete_download_defaults_delete_file_to_false() {
        let id = Uuid::new_v4();
        let req: Request =
            serde_json::from_value(json!({ "cmd": "DeleteDownload", "id": id })).unwrap();
        match req {
            Request::DeleteDownload {
                id: got,
                delete_file,
            } => {
                assert_eq!(got, id);
                assert!(!delete_file);
            }
            other => panic!("decoded as {other:?}"),
        }
    }

    #[test]
    fn requests_with_payloads_round_trip() {
        let mut headers = std::collections::HashMap::new();
        headers.insert("X-Test".to_string(), "1".to_string());
        let cases = [
            Request::SetCookiePassword {
                password: "not-a-real-password".to_string(),
            },
            Request::MoveFile {
                source: "/tmp/a".to_string(),
                destination: "/tmp/b".to_string(),
                daemon_id: None,
            },
            Request::SiphonChunk {
                daemon_id: "d1".to_string(),
                chunk_index: 3,
                is_last: true,
                filename: "file.bin".to_string(),
                total_size: 3,
                data: vec![0, 1, 255],
            },
            Request::StopSiphon {
                daemon_id: "d1".to_string(),
            },
            Request::CdmStart {
                url: "https://example.com/manifest.mpd".to_string(),
                license_url: "https://example.com/license".to_string(),
                headers: Some(headers),
            },
        ];
        for req in &cases {
            round_trip(req);
        }
    }

    #[test]
    fn unknown_command_is_rejected() {
        assert!(serde_json::from_value::<Request>(json!({ "cmd": "Reboot" })).is_err());
        assert!(serde_json::from_value::<Request>(json!({ "url": "x" })).is_err());
    }

    #[test]
    fn ok_response_omits_unset_fields_and_is_not_read_as_formats() {
        let ok = Response::Ok {
            status: "ok".to_string(),
            id: None,
            folder: None,
        };
        assert_eq!(
            serde_json::to_value(&ok).unwrap(),
            json!({ "status": "ok" })
        );

        let back: Response = serde_json::from_value(json!({ "status": "ok" })).unwrap();
        assert!(
            matches!(
                back,
                Response::Ok {
                    id: None,
                    folder: None,
                    ..
                }
            ),
            "{back:?}"
        );

        let id = Uuid::new_v4();
        let with_id: Response =
            serde_json::from_value(json!({ "status": "queued", "id": id, "folder": "/tmp/x" }))
                .unwrap();
        match with_id {
            Response::Ok {
                status,
                id: got,
                folder,
            } => {
                assert_eq!(status, "queued");
                assert_eq!(got, Some(id));
                assert_eq!(folder.as_deref(), Some("/tmp/x"));
            }
            other => panic!("decoded as {other:?}"),
        }
    }

    #[test]
    fn formats_response_round_trips() {
        let resp = Response::Formats {
            status: "ok".to_string(),
            formats: vec![FormatInfo {
                id: "137".to_string(),
                resolution: "1920x1080".to_string(),
                ext: "mp4".to_string(),
                note: "video only".to_string(),
            }],
        };
        let value = serde_json::to_value(&resp).unwrap();
        match serde_json::from_value::<Response>(value).unwrap() {
            Response::Formats { status, formats } => {
                assert_eq!(status, "ok");
                assert_eq!(formats.len(), 1);
                assert_eq!(formats[0].resolution, "1920x1080");
            }
            other => panic!("decoded as {other:?}"),
        }
        // An empty list is still Formats, not Ok.
        let empty: Response =
            serde_json::from_value(json!({ "status": "ok", "formats": [] })).unwrap();
        assert!(matches!(empty, Response::Formats { .. }), "{empty:?}");
    }

    #[test]
    fn error_response_round_trips() {
        let value = serde_json::to_value(Response::Error {
            error: "no such download".to_string(),
        })
        .unwrap();
        assert_eq!(value, json!({ "error": "no such download" }));
        let back: Response = serde_json::from_value(value).unwrap();
        assert!(matches!(back, Response::Error { ref error } if error == "no such download"));
    }

    #[test]
    fn queue_and_single_responses_round_trip_with_flattened_views() {
        let queue = Response::Queue {
            downloads: vec![sample_view()],
        };
        let value = serde_json::to_value(&queue).unwrap();
        // DownloadView flattens Download, so its fields sit beside the view's own.
        assert_eq!(value["downloads"][0]["url"], "https://example.com/file.zip");
        assert_eq!(value["downloads"][0]["percent"], 25);
        assert_eq!(value["downloads"][0]["status"], "downloading");
        assert_eq!(value["downloads"][0]["engine"], "ytdlp");
        match serde_json::from_value::<Response>(value).unwrap() {
            Response::Queue { downloads } => {
                assert_eq!(downloads.len(), 1);
                assert_eq!(downloads[0].download.downloaded, 50);
                assert_eq!(downloads[0].eta_secs, Some(30));
            }
            other => panic!("decoded as {other:?}"),
        }

        let single = Response::Single {
            download: Box::new(sample_view()),
        };
        let value = serde_json::to_value(&single).unwrap();
        match serde_json::from_value::<Response>(value).unwrap() {
            Response::Single { download } => {
                assert_eq!(download.rate_bytes, 1024);
                assert_eq!(download.download.status, DownloadStatus::Downloading);
            }
            other => panic!("decoded as {other:?}"),
        }

        let empty: Response = serde_json::from_value(json!({ "downloads": [] })).unwrap();
        assert!(matches!(empty, Response::Queue { ref downloads } if downloads.is_empty()));
    }
}
