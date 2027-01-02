use serde_json::Value;
use std::{
    io::Read,
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use crate::media::{self, Kind, Media};

// Drain stdout while the child is alive. Limit both memory and wall time.
fn output(tool: &str, args: &[&str], path: &Path) -> Result<Vec<u8>, String> {
    let mut command = Command::new(tool);
    command
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped());
    command.args(args).arg(path);
    if tool == "ffmpeg" {
        command.args([
            "-frames:v",
            "1",
            "-vf",
            "scale='min(iw,960)':'min(ih,720)':force_original_aspect_ratio=decrease",
            "-f",
            "image2pipe",
            "-vcodec",
            "png",
            "pipe:1",
        ]);
    }
    let mut child = command.spawn().map_err(|e| format!("{tool} · {e}"))?;
    let stdout = child.stdout.take().unwrap();
    const LIMIT: u64 = 8 * 1024 * 1024;
    let reader = thread::spawn(move || {
        let mut buf = Vec::new();
        stdout.take(LIMIT + 1).read_to_end(&mut buf).map(|_| buf)
    });
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(s)) if s.success() => break,
            Ok(Some(s)) => return Err(format!("{tool} · {s}")),
            Ok(None) if start.elapsed() < Duration::from_secs(15) => {
                thread::sleep(Duration::from_millis(25))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{tool} · probe timed out"));
            }
        }
    }
    let bytes = reader
        .join()
        .map_err(|_| "Probe reader stopped")?
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > LIMIT {
        return Err(format!("{tool} · output limit exceeded"));
    }
    Ok(bytes)
}

pub fn inspect(path: &Path) -> Result<Media, String> {
    let meta = path.metadata().map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err("Choose a local regular file".into());
    }
    let mut notes = vec![];
    let mut json = |tool: &str, args: &[&str]| {
        output(tool, args, path)
            .and_then(|b| serde_json::from_slice::<Value>(&b).map_err(|e| format!("{tool} · {e}")))
            .unwrap_or_else(|e| {
                notes.push(e);
                Value::Null
            })
    };
    let ff = json(
        "ffprobe",
        &[
            "-v",
            "error",
            "-protocol_whitelist",
            "file",
            "-show_streams",
            "-show_format",
            "-of",
            "json",
            "-i",
        ],
    );
    let mi = json("mediainfo", &["--Output=JSON"]);
    let mut m = media::normalize(path, meta.len(), &ff, &mi)
        .map_err(|e| format!("{e}\n{}", notes.join("\n")))?;
    if m.kind == Kind::Image {
        match output(
            "ffmpeg",
            &["-v", "error", "-protocol_whitelist", "file", "-i"],
            path,
        )
        .and_then(|b| image::load_from_memory(&b).map_err(|e| e.to_string()))
        {
            Ok(img) => m.preview = Some(img.to_rgba8()),
            Err(e) => notes.push(format!("Preview unavailable · {e}")),
        }
        match output(
            "exiftool",
            &[
                "-json",
                "-EXIF:all",
                "-ICC_Profile:ProfileDescription",
                "-ColorSpace",
                "-Transparency",
            ],
            path,
        ) {
            Ok(bytes) => {
                if let Ok(data) = serde_json::from_slice::<Value>(&bytes) {
                    m.tags("Image metadata", &data[0]);
                }
            }
            Err(e) => notes.push(format!("Optional EXIF reader · {e}")),
        }
    }
    m.notes = notes;
    Ok(m)
}
