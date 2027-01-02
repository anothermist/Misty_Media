use crate::console::{Tx, capture, log};
use std::{
    io,
    os::unix::process::CommandExt,
    process::{Child, Command, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};

pub struct Managed {
    child: Child,
    reaped: bool,
}
impl Managed {
    pub fn start(cmd: &mut Command, tx: &Tx) -> io::Result<Self> {
        cmd.stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0);
        log(tx, format!("$ {cmd:?}"));
        // A concurrent fork may transiently inherit a writer of a freshly
        // saved executable. ETXTBSY guarantees no program has started yet.
        let mut retries = 3;
        let mut child = loop {
            match cmd.spawn() {
                Err(e) if e.raw_os_error() == Some(libc::ETXTBSY) && retries > 0 => {
                    retries -= 1;
                    thread::sleep(Duration::from_millis(15));
                }
                result => break result?,
            }
        };
        capture(child.stdout.take().unwrap(), "out", tx.clone());
        capture(child.stderr.take().unwrap(), "err", tx.clone());
        Ok(Self {
            child,
            reaped: false,
        })
    }
    pub fn status(&mut self) -> io::Result<Option<ExitStatus>> {
        let s = self.child.try_wait()?;
        self.reaped = s.is_some();
        Ok(s)
    }
    pub fn signal(&self, sig: i32) {
        if !self.reaped {
            // SAFETY: this child is the leader of a new process group.
            // Its PID cannot be reused before we reap it.
            unsafe {
                libc::kill(-(self.child.id() as i32), sig);
            }
        }
    }
    pub fn wait(&mut self, timeout: Duration) -> io::Result<ExitStatus> {
        let start = Instant::now();
        while start.elapsed() < timeout {
            if let Some(s) = self.status()? {
                return Ok(s);
            }
            thread::sleep(Duration::from_millis(30));
        }
        Err(io::Error::new(io::ErrorKind::TimedOut, "Process timeout"))
    }
}
impl Drop for Managed {
    fn drop(&mut self) {
        if !self.reaped {
            self.signal(libc::SIGKILL);
            let _ = self.child.wait();
        }
    }
}
