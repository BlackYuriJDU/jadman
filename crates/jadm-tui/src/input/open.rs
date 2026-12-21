//! `o` / `O`: open a completed download, or its folder, with the OS handler.

use jadm_common::types::{Download, DownloadStatus};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// What the user asked to open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenKind {
    /// `o`: the downloaded file itself.
    File,
    /// `O`: the folder that holds it.
    Folder,
}

/// Why nothing was opened; shown as a status-bar hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenSkip {
    NotCompleted,
    NoFileName,
    Missing,
}

impl OpenSkip {
    pub fn hint(self) -> &'static str {
        match self {
            Self::NotCompleted => "Download is not completed yet",
            Self::NoFileName => "Download has no file name yet",
            Self::Missing => "File not found on disk",
        }
    }
}

/// Path to hand to the OS for `kind`, or why there is none.
///
/// Only completed downloads whose file still exists qualify. The file name
/// must be a single path component, so a stored name can never point the
/// opener outside the download's folder.
pub fn open_target(dl: &Download, kind: OpenKind) -> Result<PathBuf, OpenSkip> {
    if dl.status != DownloadStatus::Done {
        return Err(OpenSkip::NotCompleted);
    }
    let name = dl
        .filename
        .as_deref()
        .filter(|n| !n.is_empty())
        .ok_or(OpenSkip::NoFileName)?;
    let name_path = Path::new(name);
    if name_path.file_name() != Some(name_path.as_os_str()) {
        return Err(OpenSkip::Missing);
    }
    let file = Path::new(&dl.folder).join(name_path);
    if !file.is_file() {
        return Err(OpenSkip::Missing);
    }
    match kind {
        OpenKind::File => Ok(file),
        OpenKind::Folder => Ok(PathBuf::from(&dl.folder)),
    }
}

/// The platform's "open with default application" command for `path`.
///
/// The path is always passed as one argument and no shell is involved, so
/// spaces and characters such as `&` or `^` in a file name need no quoting.
/// On Windows that is why this uses `explorer <path>` (default app for a
/// file, Explorer for a folder) instead of `cmd /C start "" <path>`, where
/// `cmd` would re-parse the name.
fn opener(path: &Path) -> Command {
    #[cfg(target_os = "windows")]
    let mut cmd = Command::new("explorer");
    #[cfg(target_os = "macos")]
    let mut cmd = Command::new("open");
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut cmd = Command::new("xdg-open");
    cmd.arg(path);
    cmd
}

/// Launch the OS handler without blocking the TUI or writing over it.
pub fn spawn_open(path: &Path) -> std::io::Result<()> {
    let mut child = opener(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    // Reap the launcher when it exits so it does not linger as a zombie.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use jadm_common::types::DownloadEngine;
    use uuid::Uuid;

    fn download(folder: &Path, filename: Option<&str>, status: DownloadStatus) -> Download {
        Download {
            id: Uuid::new_v4(),
            url: "https://example.com/file.bin".into(),
            filename: filename.map(str::to_string),
            size: None,
            downloaded: 0,
            status,
            category: None,
            folder: folder.to_string_lossy().into_owned(),
            resumable: false,
            connections: 1,
            engine: DownloadEngine::Aria2c,
            format: None,
            mime_type: None,
            cookies: None,
            netscape_cookies: None,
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
    fn not_completed_is_skipped() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.bin"), b"x").unwrap();
        for status in [
            DownloadStatus::Queued,
            DownloadStatus::Scheduled,
            DownloadStatus::Downloading,
            DownloadStatus::Paused,
            DownloadStatus::Failed,
            DownloadStatus::Cancelled,
        ] {
            let dl = download(dir.path(), Some("a.bin"), status);
            assert_eq!(
                open_target(&dl, OpenKind::File),
                Err(OpenSkip::NotCompleted)
            );
            assert_eq!(
                open_target(&dl, OpenKind::Folder),
                Err(OpenSkip::NotCompleted)
            );
        }
    }

    #[test]
    fn missing_file_is_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let dl = download(dir.path(), Some("gone.bin"), DownloadStatus::Done);
        assert_eq!(open_target(&dl, OpenKind::File), Err(OpenSkip::Missing));
        assert_eq!(open_target(&dl, OpenKind::Folder), Err(OpenSkip::Missing));
    }

    #[test]
    fn missing_or_empty_name_is_skipped() {
        let dir = tempfile::tempdir().unwrap();
        for name in [None, Some("")] {
            let dl = download(dir.path(), name, DownloadStatus::Done);
            assert_eq!(open_target(&dl, OpenKind::File), Err(OpenSkip::NoFileName));
        }
    }

    #[test]
    fn directory_with_the_file_name_is_not_a_file() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        let dl = download(dir.path(), Some("sub"), DownloadStatus::Done);
        assert_eq!(open_target(&dl, OpenKind::File), Err(OpenSkip::Missing));
    }

    #[test]
    fn name_cannot_escape_the_folder() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("downloads");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(root.path().join("outside.bin"), b"x").unwrap();
        std::fs::write(folder.join("inside.bin"), b"x").unwrap();
        for name in ["../outside.bin", "./inside.bin", "/etc/hostname"] {
            let dl = download(&folder, Some(name), DownloadStatus::Done);
            assert_eq!(
                open_target(&dl, OpenKind::File),
                Err(OpenSkip::Missing),
                "{name}"
            );
        }
    }

    #[test]
    fn completed_file_opens_file_and_folder() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("movie name.mkv");
        std::fs::write(&file, b"x").unwrap();
        let dl = download(dir.path(), Some("movie name.mkv"), DownloadStatus::Done);
        assert_eq!(open_target(&dl, OpenKind::File), Ok(file));
        assert_eq!(
            open_target(&dl, OpenKind::Folder),
            Ok(dir.path().to_path_buf())
        );
    }

    #[test]
    fn opener_passes_the_path_as_one_argument() {
        let path = Path::new("/tmp/a b & c.mkv");
        let cmd = opener(path);
        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(args, vec![path.as_os_str()]);
    }

    #[test]
    fn hints_are_distinct() {
        let hints = [
            OpenSkip::NotCompleted.hint(),
            OpenSkip::NoFileName.hint(),
            OpenSkip::Missing.hint(),
        ];
        assert!(hints.iter().all(|h| !h.is_empty()));
        assert_ne!(hints[0], hints[1]);
        assert_ne!(hints[1], hints[2]);
    }
}
