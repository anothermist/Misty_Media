use crate::{
    console::{Event, Tx, log},
    media::time,
};
use serde_json::{Value, json};
use std::{
    io::{self, Read, Write},
    os::{fd::OwnedFd, unix::net::UnixStream},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug)]
pub struct Selection {
    pub audio: i32,
    pub subtitle: i32,
}
impl Default for Selection {
    fn default() -> Self {
        Self {
            audio: -1,
            subtitle: -1,
        }
    }
}
impl Selection {
    pub fn requested(self) -> bool {
        self.audio != -1 || self.subtitle != -1
    }
}

fn selected_id(list: &Value, kind: &str, index: i32) -> io::Result<i64> {
    let mut ids = list
        .as_array()
        .into_iter()
        .flatten()
        .filter(|t| t["type"] == kind && t["ff-index"] == index && t["external"] != true)
        .filter_map(|t| t["id"].as_i64());
    match (ids.next(), ids.next()) {
        (Some(id), None) => Ok(id),
        _ => Err(io::Error::other(format!(
            "No unique MPV {kind} for stream {index}"
        ))),
    }
}

#[derive(Default)]
struct Stats {
    position: Option<f64>,
    duration: Option<f64>,
    hw: Option<String>,
    dropped: Option<i64>,
}
impl Stats {
    fn update(&mut self, k: &str, v: &Value, tx: &Tx) {
        match k {
            "time-pos" => self.position = v.as_f64(),
            "duration" => self.duration = v.as_f64(),
            "hwdec-current" => self.hw = v.as_str().map(String::from),
            "frame-drop-count" => self.dropped = v.as_i64(),
            _ => return,
        }
        let mut parts = vec![];
        let mut progress = 0.;
        if let Some(pos) = self.position {
            let total = self.duration.map(time).unwrap_or_else(|| "—".into());
            parts.push(format!("{} / {total}", time(pos)));
            if let Some(d) = self.duration.filter(|d| *d > 0.) {
                progress = (pos / d).clamp(0., 1.) as f32;
            }
        }
        if let Some(hw) = &self.hw {
            parts.push(format!("HW decode  {hw}"))
        }
        if let Some(n) = self.dropped {
            parts.push(format!("Dropped  {n}"))
        }
        let _ = tx.try_send(Event::Stats(parts.join("    ·    "), progress));
    }
}
pub struct Ipc {
    socket: UnixStream,
    buf: Vec<u8>,
    selection: Selection,
    stats: Stats,
    pending: usize,
    expected: [Option<Value>; 2],
    started: Instant,
    ready: bool,
    pub reason: Option<String>,
}
impl Ipc {
    pub fn attach(cmd: &mut Command, selection: Selection) -> io::Result<Self> {
        let (socket, child) = UnixStream::pair()?;
        socket.set_read_timeout(Some(Duration::from_millis(2)))?;
        socket.set_write_timeout(Some(Duration::from_millis(300)))?;
        cmd.stdin(Stdio::from(OwnedFd::from(child)));
        cmd.args([
            "--input-ipc-client=fd://0",
            "--input-terminal=no",
            "--idle=no",
            "--keep-open=no",
            "--loop-file=no",
            "--loop-playlist=no",
            "--terminal=yes",
            "--msg-color=no",
        ]);
        if selection.requested() {
            cmd.args(["--pause=yes", "--demuxer=lavf"]);
        }
        Ok(Self {
            socket,
            buf: vec![],
            selection,
            stats: Stats::default(),
            pending: 0,
            expected: [None, None],
            started: Instant::now(),
            ready: false,
            reason: None,
        })
    }
    fn send(&mut self, id: u32, cmd: Value) -> io::Result<()> {
        writeln!(self.socket, "{}", json!({"command":cmd,"request_id":id}))
    }
    pub fn observe(&mut self) -> io::Result<()> {
        for (i, name) in ["time-pos", "duration", "hwdec-current", "frame-drop-count"]
            .iter()
            .enumerate()
        {
            self.send(1, json!(["observe_property", i + 1, name]))?;
        }
        Ok(())
    }
    pub fn quit(&mut self) {
        let _ = self.send(2, json!(["quit"]));
    }
    fn event(&mut self, event: Value, tx: &Tx) -> io::Result<()> {
        match event["event"].as_str() {
            Some("property-change") => {
                self.stats
                    .update(event["name"].as_str().unwrap_or(""), &event["data"], tx)
            }
            Some("file-loaded") => {
                log(tx, "[mpv] File loaded");
                if self.selection.requested() {
                    self.send(10, json!(["get_property", "track-list"]))?
                } else {
                    self.ready = true;
                }
            }
            Some("end-file") => {
                let reason = event["reason"].as_str().unwrap_or("unknown");
                log(tx, format!("[mpv] End of file · {reason}"));
                if reason != "redirect" {
                    self.reason = Some(reason.into());
                }
            }
            _ => (),
        }
        let id = event["request_id"].as_u64().unwrap_or(0);
        if id >= 10 && event["error"] != "success" {
            return Err(io::Error::other(format!(
                "MPV selection failed · {}",
                event["error"]
            )));
        }
        if id == 10 {
            for (key, kind, index) in [
                ("aid", "audio", self.selection.audio),
                ("sid", "sub", self.selection.subtitle),
            ] {
                if index == -1 {
                    continue;
                }
                let value = if key == "sid" && index == -2 {
                    json!("no")
                } else {
                    json!(selected_id(&event["data"], kind, index)?)
                };
                self.expected[usize::from(key == "sid")] = Some(value.clone());
                self.send(11, json!(["set_property", key, value]))?;
                log(tx, format!("[mpv] {key} = {value}"));
                self.pending += 1;
            }
        } else if id == 11 && self.pending > 0 {
            self.pending -= 1;
            if self.pending == 0 {
                for (i, key) in ["aid", "sid"].iter().enumerate() {
                    if self.expected[i].is_some() {
                        self.send(13 + i as u32, json!(["get_property", key]))?;
                    }
                }
            }
        } else if matches!(id, 13 | 14) {
            let expected = self.expected[(id - 13) as usize]
                .take()
                .ok_or_else(|| io::Error::other("Unexpected MPV track reply"))?;
            let actual = &event["data"];
            if actual != &expected && !(expected == "no" && actual == false) {
                return Err(io::Error::other(format!(
                    "MPV track mismatch: requested {expected}, got {actual}"
                )));
            }
            if self.expected.iter().all(Option::is_none) {
                self.send(12, json!(["set_property", "pause", false]))?;
            }
        } else if id == 12 {
            self.ready = true;
            log(tx, "[mpv] Track selection accepted");
        }
        Ok(())
    }
    pub fn poll(&mut self, tx: &Tx) -> io::Result<()> {
        if !self.ready && self.started.elapsed() > Duration::from_secs(20) {
            return Err(io::Error::other("MPV file load timed out"));
        }
        let mut block = [0; 8192];
        for _ in 0..32 {
            match self.socket.read(&mut block) {
                Ok(0) => break,
                Ok(n) => {
                    self.buf.extend_from_slice(&block[..n]);
                    if self.buf.len() > 4 * 1024 * 1024 {
                        return Err(io::Error::other("MPV message too large"));
                    }
                    while let Some(pos) = self.buf.iter().position(|&b| b == b'\n') {
                        let msg = serde_json::from_slice(&self.buf[..pos])?;
                        self.buf.drain(..=pos);
                        self.event(msg, tx)?;
                    }
                }
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::WouldBlock
                            | io::ErrorKind::TimedOut
                            | io::ErrorKind::ConnectionReset
                    ) =>
                {
                    break;
                }
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}
#[test]
fn use_runtime_stream_ids() {
    let tracks = json!([{"type":"audio","ff-index":5,"id":21},{"type":"sub","ff-index":2,"id":2},{"type":"audio","ff-index":5,"id":22,"external":true}]);
    assert_eq!(selected_id(&tracks, "audio", 5).unwrap(), 21);
    assert!(selected_id(&tracks, "audio", 2).is_err());
    assert!(selected_id(&json!([tracks[0], tracks[0]]), "audio", 5).is_err());
}

#[test]
fn verify_readback_before_resuming() {
    let (tx, _) = std::sync::mpsc::sync_channel(8);
    let mut cmd = Command::new("mpv");
    let mut ipc = Ipc::attach(
        &mut cmd,
        Selection {
            audio: 5,
            subtitle: -1,
        },
    )
    .unwrap();
    ipc.event(
        json!({"request_id":10,"error":"success","data":[{"type":"audio","ff-index":5,"id":7}]}),
        &tx,
    )
    .unwrap();
    ipc.event(json!({"request_id":11,"error":"success"}), &tx)
        .unwrap();
    assert!(
        ipc.event(json!({"request_id":13,"error":"success","data":2}), &tx)
            .is_err()
    );
    assert!(!ipc.ready);
}
