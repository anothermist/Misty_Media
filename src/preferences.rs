//! Slint edits a draft. Only Save writes it back to persistent settings.
use crate::MainWindow;
use misty_media::{
    config::Config,
    media::Media,
    selection::{self, Audio, Fallback, Sdh, Style, Subtitles},
};

pub const AUDIO: i32 = 6;
pub const SUBTITLES: i32 = 7;

pub fn open(ui: &MainWindow, cfg: &Config, dialog: i32) {
    ui.set_problem("".into());
    let (enabled, languages) = match dialog {
        AUDIO => {
            let a = &cfg.audio_track;
            ui.set_preferred_title(a.title.as_str().into());
            ui.set_skip_commentary(a.skip_commentary);
            ui.set_skip_description(a.skip_description);
            ui.set_default_fallback(a.fallback_default);
            (a.enabled, &a.languages)
        }
        SUBTITLES => {
            let s = &cfg.subtitle_track;
            ui.set_sub_style(i32::from(s.style == Style::Forced));
            ui.set_sdh(match s.sdh {
                Sdh::Either => 0,
                Sdh::Prefer => 1,
                Sdh::Avoid => 2,
            });
            ui.set_sub_fallback(i32::from(s.fallback == Fallback::Player));
            (s.enabled, &s.languages)
        }
        _ => return,
    };
    ui.set_use_preferences(enabled);
    ui.set_languages(languages.join(", ").into());
    ui.set_modal(dialog);
}

pub fn apply(ui: &MainWindow, cfg: &mut Config) -> Result<(), String> {
    let enabled = ui.get_use_preferences();
    let languages = selection::languages(ui.get_languages().as_str())?;
    match ui.get_modal() {
        AUDIO => {
            cfg.audio_track = Audio {
                enabled,
                languages,
                title: ui.get_preferred_title().trim().to_owned(),
                skip_commentary: ui.get_skip_commentary(),
                skip_description: ui.get_skip_description(),
                fallback_default: ui.get_default_fallback(),
            }
        }
        SUBTITLES => {
            cfg.subtitle_track = Subtitles {
                enabled,
                languages,
                style: if ui.get_sub_style() == 1 {
                    Style::Forced
                } else {
                    Style::Full
                },
                sdh: match ui.get_sdh() {
                    1 => Sdh::Prefer,
                    2 => Sdh::Avoid,
                    _ => Sdh::Either,
                },
                fallback: if ui.get_sub_fallback() == 1 {
                    Fallback::Player
                } else {
                    Fallback::Off
                },
            }
        }
        _ => return Err("Invalid track dialog".into()),
    }
    Ok(())
}

pub fn resolve(ui: &MainWindow, cfg: &Config, media: &Media) {
    let a = selection::audio(&media.tracks, &cfg.audio_track);
    let s = selection::subtitle(&media.tracks, &cfg.subtitle_track);
    ui.set_auto_audio(a.index);
    ui.set_auto_sub(s.index);
    ui.set_audio_reason(a.reason.into());
    ui.set_sub_reason(s.reason.into());
}

#[cfg(test)]
mod tests {
    use super::*;
    use slint::{
        ComponentHandle, PhysicalSize,
        platform::{self, Key, WindowEvent},
    };

    #[test]
    fn empty_preference_fields_do_not_save_the_hints() {
        platform::set_platform(Box::new(crate::view::tests::Offscreen)).unwrap();
        let ui = MainWindow::new().unwrap();
        let mut cfg = Config::default();
        for modal in [AUDIO, SUBTITLES] {
            open(&ui, &cfg, modal);
            assert!(ui.get_languages().is_empty());
            assert!(ui.get_preferred_title().is_empty());
            apply(&ui, &mut cfg).unwrap();
        }
        assert_eq!(cfg, Config::default());
    }

    #[test]
    fn keyboard_toggle_then_tab_into_languages() {
        platform::set_platform(Box::new(crate::view::tests::Offscreen)).unwrap();
        let ui = MainWindow::new().unwrap();
        ui.show().unwrap();
        ui.window().set_size(PhysicalSize::new(960, 620));
        open(&ui, &Config::default(), SUBTITLES);
        ui.window().take_snapshot().unwrap();
        let press = |text: slint::SharedString| {
            ui.window()
                .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
            ui.window()
                .dispatch_event(WindowEvent::KeyReleased { text });
        };
        press(Key::Space.into());
        assert!(ui.get_use_preferences());
        press(Key::Tab.into());
        for c in ["r", "u", "s"] {
            press(c.into());
        }
        assert_eq!(ui.get_languages(), "rus");
    }
}
