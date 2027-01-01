use misty_media::{
    apps::{self, Adapter},
    config::Hdr,
    console::{Event, Tx},
    hdr,
    mpv::Selection,
    playback::{End, Request},
    probe,
};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    time::Duration,
};

struct Fixture {
    root: PathBuf,
    tx: Tx,
    rx: Receiver<Event>,
}
impl Fixture {
    fn new(tag: &str) -> Self {
        let root = std::env::temp_dir().join(format!("misty ü {tag} {}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let (tx, rx) = mpsc::sync_channel(1024);
        Self { root, tx, rx }
    }
    fn script(&self, name: &str, body: &str) -> String {
        let p = self.root.join(name);
        fs::write(&p, format!("#!/bin/sh\nset -e\n{body}\n")).unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o700)).unwrap();
        p.to_str().unwrap().to_string()
    }
    fn req(&self) -> Request {
        let file = self.root.join("-café $(false).mkv");
        fs::write(&file, b"media").unwrap();
        let player = self.script("fake player", r#"printf '%s' "$1" > "$0.arg""#);
        let enable = self.script("enable", r#"echo on >> "$(dirname "$0")/events""#);
        let disable = self.script("disable", r#"echo off >> "$(dirname "$0")/events""#);
        Request {
            file,
            app: apps::custom(&player),
            selection: Selection::default(),
            hdr_video: true,
            settings: Hdr {
                auto: true,
                enable,
                disable,
            },
            dir: self.root.clone(),
        }
    }
    fn events(&self) -> String {
        fs::read_to_string(self.root.join("events")).unwrap_or_default()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn hdr_and_literal_argument() {
    let f = Fixture::new("natural");
    let r = f.req();
    let path = r.file.clone();
    assert_eq!(r.run(&AtomicBool::new(false), &f.tx).unwrap(), End::Exited);
    assert_eq!(f.events(), "on\noff\n");
    assert!(!hdr::pending(&f.root));
    assert_eq!(
        Path::new(&fs::read_to_string(f.root.join("fake player.arg")).unwrap()),
        path
    );
    let mut r = f.req();
    r.hdr_video = false;
    r.run(&AtomicBool::new(false), &f.tx).unwrap();
    assert_eq!(f.events(), "on\noff\n");
}
#[test]
fn cleanup_after_spawn_or_enable_failure() {
    let f = Fixture::new("failure");
    let r = f.req();
    fs::remove_file(&r.app.program).unwrap();
    assert_eq!(
        r.run(&AtomicBool::new(false), &f.tx).unwrap_err().kind(),
        std::io::ErrorKind::NotFound
    );
    assert_eq!(f.events(), "on\noff\n");
    let mut r2 = f.req();
    r2.settings.enable = f.script("bad", "exit 7");
    let err = r2.run(&AtomicBool::new(false), &f.tx).unwrap_err();
    assert!(err.to_string().contains("exit status: 7"), "{err}");
    assert_eq!(f.events(), "on\noff\noff\n");
    assert!(!f.root.join("fake player.arg").exists());
}
#[test]
fn contention_and_manual_recovery() {
    let f = Fixture::new("lock");
    let r = f.req();
    {
        let _guard = hdr::Session::start(&f.root, &r.settings, &f.tx).unwrap();
        assert!(hdr::Session::start(&f.root, &r.settings, &f.tx).is_err());
        assert!(hdr::manual(&f.root, &r.settings.disable, false, &f.tx).is_err());
    }
    assert_eq!(f.events(), "on\noff\n");
    let mut broken = r.settings.clone();
    broken.disable = f.script("fails", "exit 1");
    drop(hdr::Session::start(&f.root, &broken, &f.tx).unwrap());
    assert!(hdr::pending(&f.root));
    assert!(hdr::Session::start(&f.root, &r.settings, &f.tx).is_err());
    hdr::manual(&f.root, &r.settings.disable, false, &f.tx).unwrap();
    assert!(!hdr::pending(&f.root));
}
#[test]
fn stop_restores_hdr() {
    let f = Fixture::new("stop");
    let mut r = f.req();
    r.app = apps::custom(&f.script("long", "echo ready > \"$0.ready\"\nexec sleep 10"));
    let flag = AtomicBool::new(false);
    std::thread::scope(|s| {
        let h = s.spawn(|| r.run(&flag, &f.tx));
        for _ in 0..150 {
            if f.root.join("long.ready").exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        flag.store(true, Ordering::Relaxed);
        assert_eq!(h.join().unwrap().unwrap(), End::Interrupted);
    });
    assert_eq!(f.events(), "on\noff\n");
}

#[test]
#[ignore = "Requires ffmpeg, ffprobe, mediainfo and mpv with lavf"]
fn real_mpv() {
    let f = Fixture::new("live");
    let mut r = f.req();
    let srt = f.root.join("subs.srt");
    fs::write(&srt, "1\n00:00:00,000 --> 00:00:01,000\nFirst frame\n").unwrap();
    assert!(
        Command::new("ffmpeg")
            .args([
                "-loglevel",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=s=320x240:d=2",
                "-f",
                "lavfi",
                "-i",
                "sine=d=2",
                "-i"
            ])
            .arg(&srt)
            .args([
                "-map",
                "0",
                "-map",
                "1",
                "-map",
                "1",
                "-map",
                "2",
                "-c:v",
                "mpeg4",
                "-c:a",
                "aac",
                "-c:s",
                "srt",
                "-metadata:s:a:0",
                "language=eng",
                "-metadata:s:a:1",
                "language=rus",
                "-metadata:s:s:0",
                "language=rus",
                "-metadata:s:s:0",
                "title=Full"
            ])
            .arg(&r.file)
            .status()
            .unwrap()
            .success()
    );
    let m = probe::inspect(&r.file).unwrap();
    assert_eq!(m.tracks.len(), 3);
    assert_eq!(m.pixels, "320 × 240");
    let wrapper = f.script(
        "mpv-test",
        r#"exec mpv --no-config --vo=null --ao=null "$@""#,
    );
    r.app = apps::custom(&wrapper);
    r.app.adapter = Adapter::Mpv;
    use misty_media::{config::Config, selection};
    let cfg = Config::update(&f.root, |cfg| {
        cfg.audio_track.enabled = true;
        cfg.audio_track.languages = vec!["ru".into()];
        cfg.subtitle_track.enabled = true;
        cfg.subtitle_track.languages = vec!["ru".into()];
    })
    .unwrap();
    r.selection = Selection {
        audio: selection::audio(&m.tracks, &cfg.audio_track).index,
        subtitle: selection::subtitle(&m.tracks, &cfg.subtitle_track).index,
    };
    assert_eq!((r.selection.audio, r.selection.subtitle), (2, 3));
    let result = r.run(&AtomicBool::new(false), &f.tx);
    let output = f.rx.try_iter().collect::<Vec<_>>();
    eprintln!("{result:?} {output:?}");
    assert_eq!(result.unwrap(), End::Complete);
    assert!(
        output
            .iter()
            .any(|e| matches!(e,Event::Stats(_,p) if *p>0.))
    );
    for text in ["aid = 2", "sid = 1", "Track selection accepted"] {
        assert!(
            output
                .iter()
                .any(|e| matches!(e,Event::Line(s,_) if s.contains(text)))
        );
    }
    assert_eq!(f.events(), "on\noff\n");
}

#[test]
#[ignore = "Requires FFmpeg and MediaInfo"]
fn real_files() {
    use misty_media::media::Kind;
    let f = Fixture::new("files");
    let photo = f.root.join("Sample image Ω.png");
    image::RgbaImage::from_pixel(240, 160, image::Rgba([28, 30, 155, 95]))
        .save(&photo)
        .unwrap();
    let m = probe::inspect(&photo).unwrap();
    assert_eq!(m.kind, Kind::Image);
    let preview = m.preview.unwrap();
    assert_eq!(preview.dimensions(), (240, 160));
    assert_eq!(m.pixels, "240 × 160");
    assert!(
        m.details
            .iter()
            .any(|(_, k, v)| k == "Alpha channel" && v == "Present")
    );
    let audio = f.root.join("audio ü.flac");
    assert!(
        Command::new("ffmpeg")
            .args(["-loglevel", "error", "-f", "lavfi", "-i", "sine=d=1"])
            .arg(&audio)
            .status()
            .unwrap()
            .success()
    );
    let m = probe::inspect(&audio).unwrap();
    assert_eq!(m.kind, Kind::Audio);
    assert_eq!(m.tracks.len(), 1);
    assert_eq!(m.codec, "FLAC");
    assert!(!m.range.hdr());
    let bad = f.root.join("broken.mp4");
    fs::write(&bad, "This is not media").unwrap();
    assert!(probe::inspect(&bad).is_err());
}

#[test]
#[ignore = "Starts a subprocess with an isolated XDG Trash"]
fn private_trash() {
    use misty_media::files::FileStamp;
    if std::env::var_os("MISTY_TRASH_CHILD").is_some() {
        let dir = std::env::temp_dir().join(format!("private-file-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let file = dir.join("private ü.txt");
        fs::write(&file, "test").unwrap();
        FileStamp::read(&file).unwrap().trash().unwrap();
        assert!(!file.exists());
        fs::remove_dir(dir).unwrap();
        return;
    }
    let f = Fixture::new("trash");
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "private_trash", "--nocapture"])
        .env("MISTY_TRASH_CHILD", "1")
        .env("HOME", &f.root)
        .env("TMPDIR", &f.root)
        .env("XDG_DATA_HOME", &f.root)
        .env("GIO_USE_VFS", "local")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(f.root.join("Trash/files/private ü.txt")).unwrap(),
        "test"
    );
}
#[test]
fn unsupervised_hdr_is_rejected() {
    let f = Fixture::new("handoff");
    let mut req = f.req();
    req.app.adapter = Adapter::Clapper;
    assert!(req.run(&AtomicBool::new(false), &f.tx).is_err());
    assert!(f.events().is_empty());
}

#[test]
#[ignore = "Requires ExifTool, ffprobe and MediaInfo"]
fn embedded_exif() {
    let f = Fixture::new("exif");
    let photo = f.root.join("with camera data.jpg");
    image::RgbImage::from_pixel(60, 40, image::Rgb([10, 20, 30]))
        .save(&photo)
        .unwrap();
    assert!(
        Command::new("exiftool")
            .args(["-overwrite_original", "-EXIF:Model=Test camera"])
            .arg(&photo)
            .status()
            .unwrap()
            .success()
    );
    let m = probe::inspect(&photo).unwrap();
    assert!(
        m.details
            .iter()
            .any(|(g, k, v)| g == "Image metadata" && k == "Model" && v == "Test camera")
    );
}

#[test]
#[ignore = "Requires VLC 3 with Matroska, FLAC, ASS and dummy outputs"]
fn real_vlc_mkv() {
    let f = Fixture::new("vlc");
    let file = f.root.join("Mixed tracks.mkv");
    let subs = f.root.join("text.srt");
    fs::write(&subs, "1\n00:00:00,000 --> 00:00:00,500\nExample\n").unwrap();
    assert!(
        Command::new("ffmpeg")
            .args([
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=s=320x180:d=1",
                "-f",
                "lavfi",
                "-i",
                "sine=d=1",
                "-i"
            ])
            .arg(&subs)
            .args([
                "-map", "0", "-map", "1", "-map", "1", "-map", "2", "-map", "2", "-c:v", "mpeg4",
                "-c:a:0", "aac", "-c:a:1", "flac", "-c:s:0", "srt", "-c:s:1", "ass"
            ])
            .arg(&file)
            .status()
            .unwrap()
            .success()
    );
    let media = probe::inspect(&file).unwrap();
    assert!(media.vlc_tracks);
    for subtitle in [4, -2] {
        let ids = misty_media::vlc::ordinals(&media, Selection { audio: 2, subtitle }).unwrap();
        let mut cmd = Command::new("timeout");
        cmd.args([
            "12",
            "vlc",
            "-I",
            "dummy",
            "--aout=dummy",
            "--vout=dummy",
            "--ignore-config",
            "--no-dbus",
            "-vv",
        ])
        .env("HOME", &f.root)
        .env("LC_ALL", "C")
        .env("XDG_CONFIG_HOME", &f.root)
        .env("XDG_DATA_HOME", &f.root);
        misty_media::vlc::configure(&mut cmd, ids);
        let out = cmd.arg(&file).output().unwrap();
        let log = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success() && log.contains("EOF reached"), "{log}");
        assert!(log.contains("using audio decoder module \"flac\""), "{log}");
        if subtitle == -2 {
            assert!(!log.contains("using spu decoder module"), "{log}");
        } else {
            assert!(log.contains("using spu decoder module \"libass\""), "{log}");
        }
    }
}

#[test]
fn failed_player_and_disable_keep_recovery_marker() {
    let f = Fixture::new("dual-failure");
    let mut r = f.req();
    r.settings.disable = f.script(
        "failed cleanup",
        r#"echo attempted >> "$(dirname "$0")/events"
exit 2"#,
    );
    fs::remove_file(&r.app.program).unwrap();
    let err = r.run(&AtomicBool::new(false), &f.tx).unwrap_err();
    assert!(hdr::pending(&f.root));
    assert_eq!(f.events(), "on\nattempted\n");
    assert!(err.to_string().contains("cleanup"), "{err}");
}

#[test]
fn cancelled_before_launch_never_owns_hdr() {
    let f = Fixture::new("early-stop");
    assert_eq!(
        f.req().run(&AtomicBool::new(true), &f.tx).unwrap(),
        End::Exited
    );
    assert!(f.events().is_empty());
    assert!(!hdr::pending(&f.root));
}

#[test]
fn nonzero_player_exit_releases_hdr_once() {
    let f = Fixture::new("crash");
    let mut r = f.req();
    r.app = apps::custom(&f.script("crash", "exit 5"));
    assert!(r.run(&AtomicBool::new(false), &f.tx).is_err());
    assert_eq!(f.events(), "on\noff\n");
    assert!(!hdr::pending(&f.root));
}
