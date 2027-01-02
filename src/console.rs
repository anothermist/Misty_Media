use std::{collections::VecDeque, io::Read, sync::mpsc::SyncSender, thread};

#[derive(Debug, Clone)]
pub enum Event {
    Line(String, bool),
    Stats(String, f32),
    Hdr(String),
}
pub type Tx = SyncSender<Event>;
pub fn log(tx: &Tx, msg: impl Into<String>) {
    let _ = tx.try_send(Event::Line(msg.into(), false));
}

#[derive(Default)]
pub struct Console {
    lines: VecDeque<String>,
    replace: bool,
    bytes: usize,
}
impl Console {
    pub fn push(&mut self, line: String, replace: bool) {
        if self.replace
            && let Some(prev) = self.lines.pop_back()
        {
            self.bytes -= prev.len()
        }
        let line: String = line.chars().take(4096).collect();
        self.bytes += line.len();
        self.lines.push_back(line);
        self.replace = replace;
        while self.lines.len() > 400 || self.bytes > 65536 {
            self.bytes -= self.lines.pop_front().unwrap().len();
        }
    }
    pub fn text(&self) -> String {
        self.lines
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("\n")
    }
}

pub fn capture(mut source: impl Read + Send + 'static, tag: &'static str, tx: Tx) {
    thread::spawn(move || {
        let mut pending = vec![];
        let mut escape = 0;
        let mut returned = false;
        let mut block = [0u8; 2048];
        let flush = |data: &mut Vec<u8>, replace| {
            if data.is_empty() {
                return;
            }
            let line = format!("[{tag}] {}", String::from_utf8_lossy(data));
            let _ = tx.try_send(Event::Line(line, replace));
            data.clear();
        };
        while let Ok(n) = source.read(&mut block) {
            if n == 0 {
                break;
            }
            for &b in &block[..n] {
                if returned {
                    flush(&mut pending, b != b'\n');
                    returned = false;
                    if b == b'\n' {
                        continue;
                    }
                }
                match (escape, b) {
                    (0, 27) => escape = 1,
                    (1, b'[') => escape = 2,
                    (1, b']') => escape = 3,
                    (1, _) | (2, 0x40..=0x7e) | (3, 7) | (4, b'\\') => escape = 0,
                    (3, 27) => escape = 4,
                    (4, _) => escape = 3,
                    (0, b'\n') => flush(&mut pending, false),
                    (0, b'\r') => returned = true,
                    (0, b'\t' | 32..=255) => pending.push(b),
                    _ => (),
                }
                if pending.len() >= 4096 {
                    flush(&mut pending, false)
                }
            }
        }
        flush(&mut pending, false);
    });
}
#[test]
fn ansi_and_progress() {
    let (tx, rx) = std::sync::mpsc::sync_channel(20);
    capture(
        &b"\x1b[32mstart\x1b[0m\r\n1%\r10%\r100%\nend"[..],
        "test",
        tx,
    );
    let mut c = Console::default();
    for ev in rx {
        if let Event::Line(s, b) = ev {
            c.push(s, b)
        }
    }
    assert_eq!(c.text(), "[test] start\n[test] 100%\n[test] end");
}
