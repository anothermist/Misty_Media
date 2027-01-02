use super::{Entry, Launcher, MainWindow, Stream};
use misty_media::{
    apps::{self, Adapter, App},
    config::Config,
    media::Media,
};
use slint::{Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};

fn model<T: 'static + Clone>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}
pub fn launchers(ui: &MainWindow, cfg: &Config, media: &Media, apps: &[App]) {
    let items: Vec<Launcher> = cfg
        .slots(media.kind)
        .iter()
        .map(|key| {
            let app = apps::resolve(apps, key);
            Launcher {
                label: app.name.into(),
                logo: app
                    .icon
                    .and_then(|p| Image::load_from_path(&p).ok())
                    .unwrap_or_default(),
                available: app.available,
                tracks: app.available
                    && (app.adapter == Adapter::Mpv
                        || (app.adapter == Adapter::Vlc && media.vlc_tracks)),
            }
        })
        .collect();
    ui.set_slot(items.iter().position(|a| a.available).unwrap_or(0) as i32);
    ui.set_launchers(model(items));
    ui.set_choices(model(
        apps.iter()
            .map(|a| {
                if a.available {
                    a.name.clone().into()
                } else {
                    format!("{} (unavailable)", a.name).into()
                }
            })
            .collect(),
    ));
}
pub fn show(ui: &MainWindow, m: &Media) {
    ui.set_kind(m.kind.name().into());
    ui.set_resolution(m.class.as_str().into());
    ui.set_pixels(m.pixels.as_str().into());
    ui.set_range(m.range.label().into());
    ui.set_hdr(m.range.hdr());
    ui.set_codec(m.codec.as_str().into());
    ui.set_fps(m.fps.as_str().into());
    ui.set_depth(m.depth.as_str().into());
    ui.set_duration(m.duration.as_str().into());
    ui.set_size(m.size.as_str().into());
    ui.set_entries(model(
        m.details
            .iter()
            .map(|(g, k, v)| Entry {
                group: g.as_str().into(),
                label: k.as_str().into(),
                value: v.as_str().into(),
            })
            .collect(),
    ));
    let rows = |sub| {
        model(
            m.tracks
                .iter()
                .filter(|t| t.sub == sub)
                .enumerate()
                .map(|(i, t)| {
                    let show =
                        |s: &str| slint::SharedString::from(if s.is_empty() { "—" } else { s });
                    Stream {
                        idx: t.index.and_then(|x| x.try_into().ok()).unwrap_or(-1),
                        number: (i + 1).to_string().into(),
                        language: show(&t.language),
                        title: show(&t.title),
                        codec: show(&t.codec),
                        channels: show(&t.channels),
                        sample: show(&t.sample),
                        bitrate: show(&t.bitrate),
                        flags: t.flags.as_str().into(),
                    }
                })
                .collect(),
        )
    };
    ui.set_audio(rows(false));
    ui.set_subtitles(rows(true));
    ui.set_aid(-1);
    ui.set_sid(-1);
    ui.set_preview(
        m.preview
            .as_ref()
            .map(|p| {
                Image::from_rgba8(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
                    p.as_raw(),
                    p.width(),
                    p.height(),
                ))
            })
            .unwrap_or_default(),
    );
    ui.set_ready(true);
}
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use slint::{
        ComponentHandle, PhysicalSize,
        platform::{
            self,
            software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
        },
    };
    use std::{path::Path, rc::Rc};
    pub(crate) struct Offscreen;
    impl platform::Platform for Offscreen {
        fn create_window_adapter(
            &self,
        ) -> Result<Rc<dyn platform::WindowAdapter>, slint::PlatformError> {
            Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
        }
    }
    #[test]
    fn render_layouts() {
        platform::set_platform(Box::new(Offscreen)).unwrap();
        let ui = MainWindow::new().unwrap();
        ui.set_app_version(env!("CARGO_PKG_VERSION").into());
        let mut ff = serde_json::json!({"format":{"format_name":"matroska,webm","duration":5741,"bit_rate":12766292},
            "streams":[{"codec_type":"video","width":3840,"height":2160,"codec_name":"hevc","profile":"Main 10","bits_per_raw_sample":"10","avg_frame_rate":"24000/1001","color_transfer":"smpte2084","color_primaries":"bt2020"},
            {"index":1,"codec_type":"audio","codec_name":"eac3","sample_rate":48000,"channel_layout":"5.1","bit_rate":640000,"tags":{"language":"eng","title":"Original"},"disposition":{"default":1}},
            {"index":3,"codec_type":"audio","codec_name":"aac","sample_rate":48000,"channel_layout":"stereo","bit_rate":192000,"tags":{"language":"deu","title":"Commentary"}},
            {"index":4,"codec_type":"subtitle","codec_name":"subrip","tags":{"language":"eng","title":"Full"},"disposition":{"hearing_impaired":1}},
            {"index":5,"codec_type":"subtitle","codec_name":"subrip","tags":{"language":"eng","title":"Signs and dialogue"},"disposition":{"forced":1}}]});
        for i in 6..24 {
            let sub = i % 2 == 0;
            let lang = ["rus", "ukr", "fra", "spa", "jpn", "ita"][(i / 2) % 6];
            let title = match i {
                6 => "Forced",
                8 => "Full · Studio edition with extended translated dialogue and signs",
                7 => "Theatrical dub",
                9 => "Alternate mix",
                _ if sub => "Full",
                _ => "Original mix",
            };
            ff["streams"]
                .as_array_mut()
                .unwrap()
                .push(serde_json::json!({
                    "index":i,"codec_type":if sub{"subtitle"}else{"audio"},
                    "codec_name":if sub{"ass"}else{"ac3"},
                    "sample_rate":48000,"channel_layout":"5.1","bit_rate":384000,
                    "tags":{"language":lang,"title":title}
                }));
        }
        let mi = serde_json::json!({"media":{"track":[{"@type":"General","Format":"Matroska"},{"@type":"Video","HDR_Format":"HDR10+"},{"@type":"Audio","StreamOrder":"1"},{"@type":"Audio","StreamOrder":"3"},{"@type":"Text","StreamOrder":"4"}]}});
        let name = "Aurora · Northern Lights.mkv";
        let m = misty_media::media::normalize(Path::new(name), 8589934592, &ff, &mi).unwrap();
        ui.set_filename(name.into());
        let mut apps = apps::discover(m.kind);
        apps[0].available = true;
        let mut cfg = Config::default();
        cfg.audio_track.enabled = true;
        cfg.audio_track.languages = vec!["eng".into(), "ukr".into()];
        cfg.audio_track.title = "Original".into();
        cfg.subtitle_track.enabled = true;
        cfg.subtitle_track.languages = vec!["eng".into(), "rus".into()];
        launchers(&ui, &cfg, &m, &apps);
        show(&ui, &m);
        crate::preferences::resolve(&ui, &cfg, &m);
        ui.show().unwrap();
        assert_eq!(ui.get_effective_aid(), 1);
        assert_eq!(ui.get_effective_sid(), 4);
        for (w, h) in [(960, 620), (1250, 824), (1880, 980)] {
            for modal in [0, 6, 7, -1, 2, 1, 3, 5] {
                if modal > 0 && modal < 6 && w != 1250 {
                    continue;
                }
                if modal == 6 || modal == 7 {
                    crate::preferences::open(&ui, &cfg, modal);
                    if w == 1250 {
                        // Show the empty-field examples in the documentation snapshots.
                        ui.set_languages("".into());
                        ui.set_preferred_title("".into());
                        if modal == crate::preferences::SUBTITLES {
                            ui.set_sdh(2);
                            ui.set_sub_fallback(1);
                        }
                    }
                }
                ui.set_console_page(modal == -1);
                ui.set_modal(modal.max(0));
                if modal == -1 {
                    ui.set_console("[inspect] Aurora · Northern Lights.mkv".into());
                }
                ui.window().set_size(PhysicalSize::new(w, h));
                let pixels = ui.window().take_snapshot().unwrap();
                assert_eq!((pixels.width(), pixels.height()), (w, h));
                assert!(
                    pixels
                        .as_bytes()
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .any(|c| c[0] > 100)
                );
                if let Some(dir) = std::env::var_os("MISTY_SNAPSHOTS") {
                    image::save_buffer(
                        Path::new(&dir).join(format!("{w}-{modal}.png")),
                        pixels.as_bytes(),
                        w,
                        h,
                        image::ColorType::Rgba8,
                    )
                    .unwrap();
                }
            }
        }
        ui.set_modal(0);
        ui.set_console_page(false);
        ui.window()
            .dispatch_event(platform::WindowEvent::ScaleFactorChanged { scale_factor: 1.5 });
        ui.window().set_size(PhysicalSize::new(1880, 980));
        let pixels = ui.window().take_snapshot().unwrap();
        assert_eq!((pixels.width(), pixels.height()), (1880, 980));
    }
}
