use crate::{
    apps::executable,
    config::Hdr,
    console::{Event, Tx, log},
    process::Managed,
};
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

struct Lock(File);
impl Drop for Lock {
    fn drop(&mut self) {
        // A concurrent fork may briefly hold a duplicate descriptor.
        // Release the advisory lock explicitly before closing our handle.
        let _ = self.0.unlock();
    }
}
fn lock(dir: &Path) -> io::Result<Lock> {
    fs::create_dir_all(dir)?;
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("hdr.lock"))?;
    match file.try_lock() {
        Ok(()) => (),
        Err(fs::TryLockError::WouldBlock) => {
            return Err(io::Error::other("Another session owns HDR"));
        }
        Err(fs::TryLockError::Error(e)) => return Err(e),
    }
    Ok(Lock(file))
}
pub fn pending(dir: &Path) -> bool {
    dir.join("hdr.pending").exists()
}

fn script(name: &str, enable: bool, tx: &Tx) -> io::Result<()> {
    if !executable(Path::new(name)) {
        return Err(io::Error::other(
            "Choose an executable HDR script with an absolute path",
        ));
    }
    let action = if enable { "Enable" } else { "Disable" };
    let report = |s: String| {
        log(tx, format!("[HDR] {s}"));
        let _ = tx.try_send(Event::Hdr(s));
    };
    report(format!("{action} · running"));
    let result = Managed::start(Command::new(name).stdin(Stdio::null()), tx)
        .and_then(|mut c| c.wait(Duration::from_secs(15)));
    match result {
        Ok(status) if status.success() => {
            report(format!("{action} · {status}"));
            Ok(())
        }
        other => {
            let error = match other {
                Ok(s) => s.to_string(),
                Err(e) => e.to_string(),
            };
            let msg = format!("{action} script failed · {error}");
            report(msg.clone());
            Err(io::Error::other(msg))
        }
    }
}

pub fn manual(dir: &Path, name: &str, enable: bool, tx: &Tx) -> io::Result<()> {
    let _lock = lock(dir)?;
    if enable && pending(dir) {
        return Err(io::Error::other(
            "Previous HDR session needs cleanup. Run Disable first.",
        ));
    }
    script(name, enable, tx)?;
    if !enable && pending(dir) {
        fs::remove_file(dir.join("hdr.pending"))?
    }
    Ok(())
}

pub struct Session<'a> {
    _lock: Lock,
    marker: PathBuf,
    disable: &'a str,
    tx: &'a Tx,
    armed: bool,
}
impl<'a> Session<'a> {
    pub fn start(dir: &Path, cfg: &'a Hdr, tx: &'a Tx) -> io::Result<Self> {
        let guard = lock(dir)?;
        if !executable(Path::new(&cfg.disable)) || !executable(Path::new(&cfg.enable)) {
            return Err(io::Error::other("Both HDR scripts must be executable"));
        }
        let marker = dir.join("hdr.pending");
        File::create_new(&marker).map_err(|e|if e.kind()==io::ErrorKind::AlreadyExists{
            io::Error::other("Unfinished HDR session. Verify the display and run Disable in HDR settings.")
        }else{e})?.sync_all()?;
        let mut session = Self {
            _lock: guard,
            marker,
            disable: &cfg.disable,
            tx,
            armed: true,
        };
        // Arm before starting. A failing script may already have changed the display.
        if let Err(enable) = script(&cfg.enable, true, tx) {
            return match session.finish() {
                Ok(()) => Err(enable),
                Err(cleanup) => Err(io::Error::other(format!(
                    "{enable} · HDR cleanup failed: {cleanup}"
                ))),
            };
        }
        Ok(session)
    }
    pub fn finish(&mut self) -> io::Result<()> {
        if self.armed {
            self.armed = false;
            script(self.disable, false, self.tx)?;
            fs::remove_file(&self.marker)?;
        }
        Ok(())
    }
}
impl Drop for Session<'_> {
    fn drop(&mut self) {
        if let Err(e) = self.finish() {
            log(self.tx, format!("[HDR] Cleanup required · {e}"))
        }
    }
}
