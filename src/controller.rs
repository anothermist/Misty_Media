use crate::{MainWindow, preferences, view};
use misty_media::{
    apps::{self, Adapter, App},
    config::{Config, Hdr},
    console::{Console, Event, Tx},
    files::FileStamp,
    hdr,
    media::{Kind, Media},
    mpv::Selection,
    playback::{End, Request},
    probe,
};
use slint::{
    ComponentHandle, Timer, TimerMode,
    winit_030::{EventResult, WinitWindowAccessor, winit},
};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

struct Inspected {
    path: PathBuf,
    stamp: FileStamp,
    trashable: bool,
    media: Media,
    apps: Vec<App>,
}
enum ResultView {
    Media(Box<Inspected>),
    Picked(i32, Option<PathBuf>),
    Finished(End),
    Saved(Box<Config>),
    Manual,
    Trashed,
}
type Job = JoinHandle<Result<ResultView, String>>;
struct State {
    dir: PathBuf,
    cfg: Config,
    current: Option<Box<Inspected>>,
    editing: usize,
    console: Console,
    tx: Tx,
    rx: Receiver<Event>,
    job: Option<Job>,
    stop: Arc<AtomicBool>,
    needs_join: bool,
}
fn message(ui: &MainWindow, msg: &str) {
    ui.set_status(msg.into());
    if ui.get_modal() != 0 {
        ui.set_problem(msg.into())
    }
}
impl State {
    fn new(dir: PathBuf, ui: &MainWindow) -> Self {
        let (tx, rx) = mpsc::sync_channel(512);
        let cfg = Config::load(&dir).unwrap_or_else(|e| {
            let _ = tx.try_send(Event::Line(
                format!("[settings] {e} · using defaults, original file preserved"),
                false,
            ));
            Config::default()
        });
        ui.set_auto_hdr(cfg.hdr.auto);
        if hdr::pending(&dir) {
            let warn =
                "HDR session pending. Check the display and use Run next to Disable if needed.";
            ui.set_hdr_status(warn.into());
            let _ = tx.try_send(Event::Line(warn.into(), false));
        } else {
            ui.set_hdr_status("No script has run in this session.".into());
        }
        Self {
            dir,
            cfg,
            current: None,
            editing: 0,
            console: Console::default(),
            tx,
            rx,
            job: None,
            stop: Arc::new(AtomicBool::new(false)),
            needs_join: false,
        }
    }
    fn launch(
        &mut self,
        ui: &MainWindow,
        join: bool,
        task: impl FnOnce() -> Result<ResultView, String> + Send + 'static,
    ) {
        if self.job.is_some() {
            return;
        }
        self.needs_join = join;
        ui.set_busy(true);
        ui.set_problem("".into());
        self.job = Some(thread::spawn(task))
    }
    fn open(&mut self, ui: &MainWindow, path: PathBuf) {
        if self.job.is_some() || ui.get_modal() != 0 {
            return;
        }
        ui.set_console_page(false);
        ui.set_ready(false);
        ui.set_can_delete(false);
        ui.set_telemetry("".into());
        ui.set_progress(0.);
        self.current = None;
        ui.set_filename(
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .as_ref()
                .into(),
        );
        message(ui, "Inspecting media…");
        self.launch(ui, false, move || {
            let path = std::path::absolute(path).map_err(|e| e.to_string())?;
            // Inspect and play the same resolved target. Do not offer Trash for
            // a symlink, even if it is replaced with a regular file later.
            let trashable = path
                .symlink_metadata()
                .map_err(|e| e.to_string())?
                .is_file();
            let path = path.canonicalize().map_err(|e| e.to_string())?;
            let stamp = FileStamp::read(&path).map_err(|e| e.to_string())?;
            let media = probe::inspect(&path)?;
            stamp.verify().map_err(|e| e.to_string())?;
            let apps = apps::discover(media.kind);
            Ok(ResultView::Media(Box::new(Inspected {
                path,
                stamp,
                trashable,
                media,
                apps,
            })))
        })
    }
    fn pick(&mut self, ui: &MainWindow, purpose: i32) {
        self.launch(ui, false, move || {
            let title = if purpose < 0 {
                "Open media file"
            } else {
                "Choose an executable"
            };
            Ok(ResultView::Picked(
                purpose,
                rfd::FileDialog::new().set_title(title).pick_file(),
            ))
        })
    }
    fn play(&mut self, ui: &MainWindow, i: usize) {
        let Some(current) = &self.current else { return };
        if self.job.is_some() || i >= 3 || ui.get_modal() != 0 {
            return;
        }
        let app = apps::resolve(&current.apps, &self.cfg.slots(current.media.kind)[i]);
        let selected = Selection {
            audio: ui.get_effective_aid(),
            subtitle: ui.get_effective_sid(),
        };
        let selection = match app.adapter {
            Adapter::Mpv => selected,
            Adapter::Vlc if current.media.vlc_tracks => {
                match misty_media::vlc::ordinals(&current.media, selected) {
                    Ok(s) => s,
                    Err(e) => {
                        message(ui, &e.to_string());
                        return;
                    }
                }
            }
            _ => Selection::default(),
        };
        let req = Request {
            file: current.path.clone(),
            app,
            selection,
            hdr_video: current.media.kind == Kind::Video && current.media.range.hdr(),
            settings: self.cfg.hdr.clone(),
            dir: self.dir.clone(),
        };
        let stamp = current.stamp.clone();
        self.stop.store(false, Ordering::Relaxed);
        let (stop, tx) = (self.stop.clone(), self.tx.clone());
        ui.set_can_delete(false);
        ui.set_telemetry("".into());
        ui.set_progress(0.);
        ui.set_playing(true);
        message(ui, "Launching player…");
        self.launch(ui, true, move || {
            stamp.verify().map_err(|e| e.to_string())?;
            req.run(&stop, &tx)
                .map(ResultView::Finished)
                .map_err(|e| e.to_string())
        })
    }
    fn configure(&mut self, ui: &MainWindow, i: usize) {
        let Some(c) = &self.current else { return };
        let Some(key) = self.cfg.slots(c.media.kind).get(i) else {
            return;
        };
        self.editing = i;
        ui.set_problem("".into());
        ui.set_choice(
            c.apps
                .iter()
                .position(|a| a.key == *key)
                .map_or(-1, |i| i as i32),
        );
        ui.set_script(if Path::new(key).is_absolute() {
            key.as_str().into()
        } else {
            "".into()
        });
        ui.set_modal(1)
    }
    fn settings(&self, ui: &MainWindow) {
        ui.set_auto_hdr(self.cfg.hdr.auto);
        ui.set_enable_script(self.cfg.hdr.enable.as_str().into());
        ui.set_disable_script(self.cfg.hdr.disable.as_str().into());
        ui.set_problem("".into());
        ui.set_modal(2)
    }
    fn save(&mut self, ui: &MainWindow) -> Result<(), String> {
        if self.job.is_some() {
            return Err("A task is in progress".into());
        }
        let dialog = ui.get_modal();
        let mut draft = self.cfg.clone();
        let mut slot = None;
        match dialog {
            1 => {
                let c = self.current.as_ref().ok_or("Open a file first")?;
                let script = ui.get_script().to_string();
                let key = if script.is_empty() {
                    c.apps
                        .get(ui.get_choice() as usize)
                        .filter(|a| a.available)
                        .ok_or("Choose an installed application")?
                        .key
                        .clone()
                } else {
                    if !apps::executable(Path::new(&script)) {
                        return Err("Choose a valid executable path".into());
                    }
                    script
                };
                slot = Some((c.media.kind, self.editing, key));
            }
            2 => {
                let hdr = Hdr {
                    auto: ui.get_auto_hdr(),
                    enable: ui.get_enable_script().to_string(),
                    disable: ui.get_disable_script().to_string(),
                };
                if hdr.auto
                    && (!apps::executable(Path::new(&hdr.enable))
                        || !apps::executable(Path::new(&hdr.disable)))
                {
                    return Err("Automatic HDR needs two valid executable paths".into());
                }
                draft.hdr = hdr;
            }
            preferences::AUDIO | preferences::SUBTITLES => preferences::apply(ui, &mut draft)?,
            _ => return Err("Invalid dialog".into()),
        }
        let dir = self.dir.clone();
        self.launch(ui, true, move || {
            let updated = Config::update(&dir, move |cfg| {
                if let Some((kind, index, key)) = slot {
                    cfg.set(kind, index, key);
                } else {
                    match dialog {
                        2 => cfg.hdr = draft.hdr,
                        preferences::AUDIO => cfg.audio_track = draft.audio_track,
                        preferences::SUBTITLES => cfg.subtitle_track = draft.subtitle_track,
                        _ => unreachable!(),
                    }
                }
            })
            .map_err(|e| e.to_string())?;
            Ok(ResultView::Saved(Box::new(updated)))
        });
        Ok(())
    }
    fn saved(&mut self, ui: &MainWindow, cfg: Config) {
        let old = std::mem::replace(&mut self.cfg, cfg);
        if let Some(c) = &self.current {
            let slot = ui.get_slot();
            if old.slots(c.media.kind) != self.cfg.slots(c.media.kind) {
                view::launchers(ui, &self.cfg, &c.media, &c.apps);
            }
            preferences::resolve(ui, &self.cfg, &c.media);
            if ui.get_modal() == 1 {
                ui.set_slot(self.editing as i32)
            } else {
                ui.set_slot(slot);
            }
        }
        ui.set_auto_hdr(self.cfg.hdr.auto);
        ui.set_modal(0);
        message(ui, "Settings saved");
    }
    fn manual(&mut self, ui: &MainWindow, on: bool) {
        let file = if on {
            ui.get_enable_script()
        } else {
            ui.get_disable_script()
        }
        .to_string();
        let dir = self.dir.clone();
        let tx = self.tx.clone();
        self.launch(ui, true, move || {
            hdr::manual(&dir, &file, on, &tx)
                .map(|_| ResultView::Manual)
                .map_err(|e| e.to_string())
        })
    }
    fn trash(&mut self, ui: &MainWindow) {
        if self.job.is_some() || !ui.get_can_delete() || ui.get_modal() != 3 {
            return;
        }
        let Some(stamp) = self
            .current
            .as_ref()
            .filter(|c| c.trashable)
            .map(|c| c.stamp.clone())
        else {
            return;
        };
        self.launch(ui, true, move || {
            stamp
                .trash()
                .map(|_| ResultView::Trashed)
                .map_err(|e| e.to_string())
        })
    }
    fn complete(&mut self, ui: &MainWindow, result: Result<ResultView, String>) {
        ui.set_busy(false);
        ui.set_playing(false);
        match result {
            Err(e) => {
                self.console.push(format!("[error] {e}"), false);
                message(ui, &e);
                ui.set_telemetry("".into());
            }
            Ok(ResultView::Picked(_, None)) => (),
            Ok(ResultView::Picked(k, Some(p))) => {
                if k == -1 {
                    self.open(ui, p);
                    return;
                }
                let Some(path) = p.to_str() else {
                    message(ui, "Executable path must be UTF-8");
                    return;
                };
                match k {
                    0 => ui.set_script(path.into()),
                    1 => ui.set_enable_script(path.into()),
                    _ => ui.set_disable_script(path.into()),
                }
            }
            Ok(ResultView::Media(c)) => {
                self.console
                    .push(format!("[inspect] {}", c.path.display()), false);
                for note in &c.media.notes {
                    self.console.push(format!("[probe] {note}"), false)
                }
                view::launchers(ui, &self.cfg, &c.media, &c.apps);
                preferences::resolve(ui, &self.cfg, &c.media);
                view::show(ui, &c.media);
                self.current = Some(c);
                message(ui, "Ready")
            }
            Ok(ResultView::Finished(end)) => {
                ui.set_telemetry("".into());
                let can = end == End::Interrupted
                    && self
                        .current
                        .as_ref()
                        .is_some_and(|c| c.trashable && c.media.kind != Kind::Image);
                ui.set_can_delete(can);
                if end == End::Complete {
                    ui.set_progress(1.)
                }
                message(
                    ui,
                    match end {
                        End::Complete => "Playback complete",
                        End::Exited => "Player closed",
                        End::Interrupted => "Playback stopped",
                        End::HandedOff => "External application returned",
                    },
                );
            }
            Ok(ResultView::Saved(cfg)) => self.saved(ui, *cfg),
            Ok(ResultView::Manual) => ui.set_status("Script finished".into()),
            Ok(ResultView::Trashed) => {
                self.current = None;
                ui.set_modal(0);
                ui.set_can_delete(false);
                ui.set_ready(false);
                ui.set_progress(0.);
                ui.set_filename("Open a file or drop it here".into());
                message(ui, "Moved to Trash");
                self.console.push("[file] Moved to Trash".into(), false);
            }
        }
    }
    fn tick(&mut self, ui: &MainWindow) {
        let mut update = false;
        for ev in self.rx.try_iter().take(256) {
            match ev {
                Event::Line(line, replace) => {
                    self.console.push(line, replace);
                    update = true;
                }
                Event::Hdr(s) => ui.set_hdr_status(s.into()),
                Event::Stats(s, p) => {
                    if ui.get_playing() {
                        ui.set_telemetry(s.into());
                        ui.set_progress(p)
                    }
                }
            }
        }
        if self.job.as_ref().is_some_and(|j| j.is_finished()) {
            let result = self
                .job
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err("Worker stopped unexpectedly".into()));
            self.complete(ui, result);
            update = true;
        }
        if update {
            ui.set_console(self.console.text().into())
        }
    }
    fn shutdown(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if self.needs_join
            && let Some(job) = self.job.take()
        {
            let _ = job.join();
        }
    }
}

// GNOME uses this ID to match a running Wayland window to its launcher.
const APP_ID: &str = "com.github.anothermist.MistyMedia";

pub fn run(path: Option<PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .select()?;
    slint::set_xdg_app_id(APP_ID)?;
    let ui = MainWindow::new()?;
    ui.set_app_version(env!("CARGO_PKG_VERSION").into());
    let state = Rc::new(RefCell::new(State::new(misty_media::config::dir()?, &ui)));
    macro_rules! wire{
        ($event:ident,|$s:ident,$w:ident $(,$arg:ident)*|$body:expr)=>{{
            let weak=ui.as_weak();
            let state=state.clone();
            ui.$event(move|$($arg),*|{
                let Some(window)=weak.upgrade()else{return};
                let $w=&window;
                let $s=&mut *state.borrow_mut();
                $body
            });
        }}
    }
    wire!(on_open, |s, w| s.pick(w, -1));
    wire!(on_browse, |s, w, i| s.pick(w, i));
    wire!(on_play, |s, w, i| s.play(w, i as usize));
    wire!(on_configure, |s, w, i| s.configure(w, i as usize));
    wire!(on_track_settings, |s, w, dialog| preferences::open(
        w, &s.cfg, dialog
    ));
    wire!(on_reset_preferences, |_s, w| preferences::open(
        w,
        &Config::default(),
        w.get_modal()
    ));
    wire!(on_inspect_settings, |s, w| s.settings(w));
    wire!(on_manual, |s, w, on| s.manual(w, on));
    wire!(on_save, |s, w| if let Err(e) = s.save(w) {
        w.set_problem(e.into())
    });
    wire!(on_clear, |s, w| {
        s.console = Console::default();
        w.set_console("".into())
    });
    wire!(on_stop, |s, w| {
        s.stop.store(true, Ordering::Relaxed);
        w.set_status("Stopping…".into())
    });
    wire!(on_trash, |s, w| s.trash(w));
    wire!(on_cancel, |s, w| {
        w.set_auto_hdr(s.cfg.hdr.auto);
        w.set_modal(0)
    });
    let drop_state = state.clone();
    let weak = ui.as_weak();
    ui.window().on_winit_window_event(move |_, ev| {
        if let winit::event::WindowEvent::DroppedFile(p) = ev
            && let Some(w) = weak.upgrade()
        {
            drop_state.borrow_mut().open(&w, p.clone());
            return EventResult::PreventDefault;
        }
        EventResult::Propagate
    });
    let exit = Arc::new(AtomicBool::new(false));
    for sig in [libc::SIGINT, libc::SIGHUP, libc::SIGTERM] {
        signal_hook::flag::register(sig, exit.clone())?;
    }
    let timer = Timer::default();
    let weak = ui.as_weak();
    let poll = state.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(80), move || {
        if exit.load(Ordering::Relaxed) {
            let _ = slint::quit_event_loop();
            return;
        }
        if let Some(ui) = weak.upgrade() {
            poll.borrow_mut().tick(&ui)
        }
    });
    if let Some(path) = path {
        state.borrow_mut().open(&ui, path);
    }
    let result = ui.run();
    timer.stop();
    state.borrow_mut().shutdown();
    Ok(result?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use slint::Model;
    use std::{fs, os::unix::fs::PermissionsExt, process::Command, time::Instant};

    #[test]
    fn desktop_id_matches_window_and_icon() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("packaging")
            .join(format!("{APP_ID}.desktop"));
        let entry = fs::read_to_string(path).unwrap();
        for key in ["Icon", "StartupWMClass"] {
            let expected = format!("{key}={APP_ID}");
            assert!(entry.lines().any(|line| line == expected));
        }
    }

    fn wait(state: &mut State, ui: &MainWindow) {
        let started = Instant::now();
        while state.job.is_some() {
            assert!(started.elapsed() < Duration::from_secs(25));
            state.tick(ui);
            thread::sleep(Duration::from_millis(25));
        }
        state.tick(ui);
    }
    #[test]
    #[ignore = "Requires external media tools including mpv"]
    fn inspect_configure_stop_and_guard_trash() {
        slint::platform::set_platform(Box::new(crate::view::tests::Offscreen)).unwrap();
        let ui = MainWindow::new().unwrap();
        let dir = std::env::temp_dir().join(format!("misty-controller-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let media = dir.join("Video ü.mkv");
        assert!(
            Command::new("ffmpeg")
                .args([
                    "-loglevel",
                    "error",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc2=s=320x180:d=6",
                    "-c:v",
                    "mpeg4"
                ])
                .arg(&media)
                .status()
                .unwrap()
                .success()
        );
        let mut state = State::new(dir.clone(), &ui);
        state.open(&ui, media.clone());
        wait(&mut state, &ui);
        assert!(ui.get_ready());
        assert!(!ui.get_playing());
        assert!(!ui.get_can_delete());
        assert_eq!(ui.get_launchers().row_count(), 3);
        let script = dir.join("Test player");
        fs::write(
            &script,
            "#!/bin/sh\nexec mpv --no-config --vo=null --ao=null \"$@\"\n",
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
        state.configure(&ui, 2);
        ui.set_script(script.to_str().unwrap().into());
        state.save(&ui).unwrap();
        assert!(ui.get_busy(), "Disk writes must run on a worker");
        wait(&mut state, &ui);
        assert_eq!(
            Config::load(&dir).unwrap().slots(Kind::Video)[2],
            script.to_str().unwrap()
        );
        state.current.as_mut().unwrap().apps[0].program = script;
        ui.set_sid(-2);
        state.play(&ui, 0);
        let start = Instant::now();
        while ui.get_progress() <= 0.
            && state.job.is_some()
            && start.elapsed() < Duration::from_secs(8)
        {
            state.tick(&ui);
            thread::sleep(Duration::from_millis(30))
        }
        assert!(ui.get_playing(), "{}", ui.get_console());
        assert!(!ui.get_console_page());
        let hidden = ui.get_console();
        ui.set_console_page(true);
        assert_eq!(ui.get_console(), hidden);
        ui.set_console_page(false);
        assert!(
            ui.get_console().contains("Track selection accepted"),
            "{}",
            ui.get_console()
        );
        state.stop.store(true, Ordering::Relaxed);
        wait(&mut state, &ui);
        assert!(ui.get_can_delete(), "{}", ui.get_console());
        assert!(media.is_file());
        state.trash(&ui);
        assert!(state.job.is_none());
        fs::rename(&media, dir.join("original")).unwrap();
        fs::write(&media, "different file").unwrap();
        ui.set_modal(3);
        state.trash(&ui);
        wait(&mut state, &ui);
        assert!(ui.get_problem().contains("changed"));
        assert!(media.is_file());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn drafts_auto_manual_and_launcher_switch() {
        slint::platform::set_platform(Box::new(crate::view::tests::Offscreen)).unwrap();
        let ui = MainWindow::new().unwrap();
        let root = std::env::temp_dir().join(format!("misty-prefs-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let mut state = State::new(root.clone(), &ui);
        let path = root.join("data.mkv");
        fs::write(&path, b"test").unwrap();
        let ff = serde_json::json!({"streams":[
         {"index":0,"codec_type":"video"},
         {"index":2,"codec_type":"audio","tags":{"language":"eng"}},
         {"index":5,"codec_type":"audio","tags":{"language":"rus"}},
         {"index":6,"codec_type":"subtitle","tags":{"language":"rus","title":"Forced"},"disposition":{"default":1}},
         {"index":9,"codec_type":"subtitle","tags":{"language":"rus","title":"Full"}}
        ]});
        let media = misty_media::media::normalize(&path, 4, &ff, &serde_json::Value::Null).unwrap();
        let mut apps = apps::discover(Kind::Video);
        apps[0].available = true;
        apps[1].available = true;
        state.complete(
            &ui,
            Ok(ResultView::Media(Box::new(Inspected {
                stamp: FileStamp::read(&path).unwrap(),
                trashable: true,
                media,
                apps,
                path,
            }))),
        );
        assert_eq!(ui.get_effective_sid(), -1);
        preferences::open(&ui, &state.cfg, preferences::SUBTITLES);
        ui.set_languages("ru, eng".into());
        ui.set_use_preferences(true);
        assert_eq!(ui.get_sub_style(), 0);
        state.save(&ui).unwrap();
        assert!(ui.get_busy(), "Disk writes must run on a worker");
        wait(&mut state, &ui);
        assert_eq!(ui.get_effective_sid(), 9);
        ui.set_sid(-2);
        assert_eq!(ui.get_effective_sid(), -2);
        ui.set_slot(1);
        preferences::open(&ui, &state.cfg, preferences::AUDIO);
        ui.set_use_preferences(true);
        ui.set_languages("rus".into());
        state.save(&ui).unwrap();
        assert!(ui.get_busy(), "Disk writes must run on a worker");
        wait(&mut state, &ui);
        assert_eq!(ui.get_slot(), 1);
        assert_eq!(ui.get_effective_sid(), -2);
        ui.set_slot(0);
        assert_eq!(ui.get_effective_aid(), 5);
        ui.set_aid(2);
        assert_eq!(ui.get_effective_aid(), 2);
        ui.set_sid(9);
        preferences::open(&ui, &state.cfg, preferences::SUBTITLES);
        ui.set_sub_style(1);
        state.save(&ui).unwrap();
        assert!(ui.get_busy(), "Disk writes must run on a worker");
        wait(&mut state, &ui);
        assert_eq!(ui.get_effective_sid(), 9);
        ui.set_sid(-1);
        assert_eq!(ui.get_effective_sid(), 6);
        preferences::open(&ui, &Config::default(), preferences::SUBTITLES);
        assert!(!ui.get_use_preferences());
        assert_eq!(ui.get_sub_style(), 0);
        // Discard the draft and reopen from the saved document.
        preferences::open(&ui, &Config::load(&root).unwrap(), preferences::SUBTITLES);
        assert_eq!(ui.get_sub_style(), 1);
        ui.set_languages("invalid".into());
        assert!(state.save(&ui).is_err());
        assert_eq!(Config::load(&root).unwrap(), state.cfg);
        view::show(&ui, &state.current.as_ref().unwrap().media);
        assert_eq!((ui.get_aid(), ui.get_sid()), (-1, -1));
        fs::remove_dir_all(root).unwrap();
    }
}
