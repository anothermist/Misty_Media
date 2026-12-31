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
                "-map", "0", "-map", "1", "-map", "1", "-map", "2", "-c:v", "mpeg4", "-c:a", "aac",
                "-c:s", "srt"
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
    r.selection = Selection {
        audio: 2,
        subtitle: 3,
    };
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
