use crate::{
    apps::{Adapter, App, which},
    config::Hdr,
    console::{Tx, log},
    hdr,
    mpv::{Ipc, Selection},
    process::Managed,
};
use std::{
    io,
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, PartialEq)]
pub enum End {
    Complete,
    Interrupted,
    HandedOff,
    Exited,
}

pub struct Request {
    pub file: PathBuf,
    pub app: App,
    /// MPV uses FFmpeg indices. VLC requires validated per-type ordinals.
    pub selection: Selection,
    pub hdr_video: bool,
    pub settings: Hdr,
    pub dir: PathBuf,
}
impl Request {
    pub fn run(self, stop: &AtomicBool, tx: &Tx) -> io::Result<End> {
        if !self.app.available || !self.file.is_file() {
            return Err(io::Error::other("File or launcher unavailable"));
        }
        let managed = matches!(
            self.app.adapter,
            Adapter::Mpv | Adapter::Vlc | Adapter::Script
        );
        let automatic = self.hdr_video && self.settings.auto;
        if automatic && !managed {
            return Err(io::Error::other(
                "Automatic HDR needs a dedicated process. Use MPV, VLC or a foreground script.",
            ));
        }
        if self.selection.requested() && !matches!(self.app.adapter, Adapter::Mpv | Adapter::Vlc) {
            return Err(io::Error::other("This launcher cannot select tracks"));
        }
        let mut cmd = if self.app.adapter == Adapter::Desktop {
            let mut cmd =
                Command::new(which("gio").ok_or_else(|| io::Error::other("GIO unavailable"))?);
            cmd.arg("launch").arg(&self.app.program);
            cmd
        } else {
            Command::new(&self.app.program)
        };
        cmd.stdin(Stdio::null());
        let mut ipc = None;
        match self.app.adapter {
            Adapter::Mpv => {
                ipc = Some(Ipc::attach(&mut cmd, self.selection)?);
                cmd.arg("--");
            }
            Adapter::Vlc => crate::vlc::configure(&mut cmd, self.selection),
            Adapter::Clapper => {
                cmd.arg("--new-window");
            }
            _ => (),
        }
        cmd.arg(&self.file);
        if stop.load(Ordering::Relaxed) {
            return Ok(End::Exited);
        }
        let mut session = if automatic {
            Some(hdr::Session::start(&self.dir, &self.settings, tx)?)
        } else {
            None
        };
        let result = (|| {
            if stop.load(Ordering::Relaxed) {
                Ok(End::Exited)
            } else {
                let mut child = Managed::start(&mut cmd, tx)?;
                // Close our copy of the child's IPC descriptor after spawning.
                drop(cmd);
                supervise(&mut child, ipc, stop, tx, managed)
            }
        })();
        if let Some(hdr) = session.as_mut()
            && let Err(cleanup) = hdr.finish()
        {
            let context = match &result {
                Ok(_) => "Playback ended".to_owned(),
                Err(e) => e.to_string(),
            };
            return Err(io::Error::other(format!(
                "{context} · HDR cleanup failed: {cleanup}"
            )));
        }
        result
    }
}

fn supervise(
    child: &mut Managed,
    mut ipc: Option<Ipc>,
    stop: &AtomicBool,
    tx: &Tx,
    managed: bool,
) -> io::Result<End> {
    if let Some(c) = &mut ipc {
        c.observe()?
    }
    let mut stopping = None;
    loop {
        if let Some(c) = &mut ipc {
            c.poll(tx)?
        }
        if let Some(status) = child.status()? {
            if let Some(c) = &mut ipc {
                let _ = c.poll(tx);
            }
            log(tx, format!("[exit] {status}"));
            if !managed {
                return if status.success() || stopping.is_some() {
                    Ok(End::HandedOff)
                } else {
                    Err(io::Error::other(status.to_string()))
                };
            }
            let reason = ipc.as_ref().and_then(|c| c.reason.as_deref());
            return match reason {
                Some("eof") => Ok(End::Complete),
                Some("error") => Err(io::Error::other("MPV reported a playback error")),
                Some("stop" | "quit") => Ok(End::Interrupted),
                _ if stopping.is_some() => Ok(End::Interrupted),
                _ if !status.success() => Err(io::Error::other(status.to_string())),
                _ => Ok(End::Exited),
            };
        }
        if stop.load(Ordering::Relaxed) && stopping.is_none() {
            log(tx, "[player] Stop requested");
            stopping = Some(Instant::now());
            if let Some(c) = &mut ipc {
                c.quit()
            } else {
                child.signal(libc::SIGTERM)
            }
        }
        if let Some(when) = stopping {
            if when.elapsed() >= Duration::from_secs(3) {
                child.signal(libc::SIGKILL)
            } else if when.elapsed() >= Duration::from_secs(1) {
                child.signal(libc::SIGTERM)
            }
        }
        thread::sleep(Duration::from_millis(35))
    }
}
