use misty_media::{
    config::Config,
    media::{Track, normalize},
    selection::*,
};
use serde_json::{Value, json};
use std::path::Path;

fn sample(streams: Value) -> Vec<Track> {
    normalize(
        Path::new("Film.mkv"),
        100,
        &json!({"streams":streams}),
        &Value::Null,
    )
    .unwrap()
    .tracks
}
fn audio_pref() -> Audio {
    Audio {
        enabled: true,
        languages: vec!["ru-RU".into()],
        ..Default::default()
    }
}
fn sub_pref() -> Subtitles {
    Subtitles {
        enabled: true,
        languages: vec!["rus".into()],
        ..Default::default()
    }
}
#[test]
fn three_audio_seven_subtitles() {
    let mut streams = vec![json!({"index":0,"codec_type":"video"})];
    for (index, lang, title) in [
        (1, "rus", "Dub, MovieDalen"),
        (2, "ukr", "Dub, Postmodern"),
        (3, "eng", "Original"),
    ] {
        streams.push(json!({"index":index,"codec_type":"audio","tags":{"language":lang,"title":title},"disposition":{"default":i32::from(index==1)}}));
    }
    for (index, lang, title) in [
        (4, "rus", "forced"),
        (5, "rus", "full"),
        (6, "ukr", "forced"),
        (7, "ukr", "full"),
        (8, "eng", "Full"),
        (9, "eng", "SDH"),
        (10, "eng", "Signs Only"),
    ] {
        streams.push(json!({"index":index,"codec_type":"subtitle","tags":{"language":lang,"title":title},"disposition":{"default":i32::from(index==4),"forced":0}}));
    }
    let tracks = sample(json!(streams));
    let mut p = sub_pref();
    assert_eq!(subtitle(&tracks, &p).index, 5);
    assert!(subtitle(&tracks, &p).reason.starts_with("#2"));
    p.style = Style::Forced;
    assert_eq!(subtitle(&tracks, &p).index, 4);
    assert!(subtitle(&tracks, &p).reason.starts_with("#1"));
    assert_eq!(audio(&tracks, &audio_pref()).index, 1);
    p.languages = languages("en-US").unwrap();
    assert_eq!(subtitle(&tracks, &p).index, 10);
    assert_eq!(subtitle(&tracks, &Subtitles::default()).index, -1);
    assert_eq!(audio(&tracks, &Audio::default()).index, -1);
}
#[test]
fn no_inference_from_default_or_absence_of_forced() {
    let tracks = sample(json!([{"codec_type":"video"},
  {"index":1,"codec_type":"subtitle","tags":{"language":"rus","title":"Full"},"disposition":{"forced":1}},
  {"index":2,"codec_type":"subtitle","tags":{"language":"rus","title":"Full Forced"}},
  {"index":3,"codec_type":"subtitle","tags":{"language":"rus","title":"Not forced"}},
  {"index":4,"codec_type":"subtitle","tags":{"language":"rus","title":"Unforced"},"disposition":{"default":1,"forced":0}},
  {"index":5,"codec_type":"subtitle","tags":{"language":"rus","title":"SDH"}}]));
    let mut p = sub_pref();
    assert_eq!(subtitle(&tracks, &p).index, -2);
    p.style = Style::Forced;
    assert_eq!(subtitle(&tracks, &p).index, -2);
    p.fallback = Fallback::Player;
    assert_eq!(subtitle(&tracks, &p).index, -1);
}
#[test]
fn stable_sdh_ranking_and_missing_languages() {
    let tracks = sample(json!([{"codec_type":"video"},
  {"index":15,"codec_type":"subtitle","tags":{"title":"Full"}},
  {"index":37,"codec_type":"subtitle","tags":{"language":"ru","title":"Полные"},"disposition":{"hearing_impaired":1,"default":1}},
  {"index":40,"codec_type":"subtitle","tags":{"language":"rus","title":"Full"}},
  {"index":43,"codec_type":"subtitle","tags":{"language":"rus","title":"Full"}},
  {"index":48,"codec_type":"subtitle","tags":{"language":"rus"},"disposition":{"forced":1}}]));
    let mut p = sub_pref();
    p.sdh = Sdh::Avoid;
    assert_eq!(subtitle(&tracks, &p).index, 40);
    p.sdh = Sdh::Prefer;
    assert_eq!(subtitle(&tracks, &p).index, 37);
    p.style = Style::Forced;
    assert_eq!(subtitle(&tracks, &p).index, 48);
    p.style = Style::Full;
    p.languages = languages("und, rus").unwrap();
    assert_eq!(subtitle(&tracks, &p).index, 15);
    p.languages = languages("uk").unwrap();
    assert_eq!(subtitle(&tracks, &p).index, -2);
}
#[test]
fn audio_only_unicode_and_exclusions() {
    let tracks = sample(json!([
 {"index":1,"codec_type":"audio","tags":{"language":"rus","title":"Commentary"}},
 {"index":4,"codec_type":"audio","tags":{"language":"ru","title":"Studio"},"disposition":{"visual_impaired":1}},
 {"index":11,"codec_type":"audio","tags":{"language":"rus","title":"Dub"},"disposition":{"default":1}},
 {"index":12,"codec_type":"audio","tags":{"language":"ru","title":"Студия Озвучки"}},
 {"index":15,"codec_type":"audio","tags":{"language":"ukr","title":"Dub"}}]));
    let mut p = audio_pref();
    p.title = "студия".into();
    assert_eq!(audio(&tracks, &p).index, 12);
    p.languages = languages("uk-UA,ru").unwrap();
    assert_eq!(audio(&tracks, &p).index, 15);
    p.languages = languages("eng").unwrap();
    assert_eq!(audio(&tracks, &p).index, 11);
    p.fallback_default = false;
    assert_eq!(audio(&tracks, &p).index, -1);
    p.languages = languages("ru").unwrap();
    p.title = "commentary".into();
    assert_eq!(audio(&tracks, &p).index, 11);
    p.skip_commentary = false;
    assert_eq!(audio(&tracks, &p).index, 1);
    p.title = "studio".into();
    assert_eq!(audio(&tracks, &p).index, 11);
}
#[test]
fn preference_examples_keep_the_first_language_priority() {
    assert_eq!(languages("ja, jpn, en, eng").unwrap(), ["jpn", "eng"]);
    assert_eq!(languages("en, eng").unwrap(), ["eng"]);
}

#[test]
fn language_aliases_and_validation() {
    assert_eq!(
        languages("de-DE,ger, deu fr_FR fre, RU en-GB").unwrap(),
        ["deu", "fra", "rus", "eng"]
    );
    assert!(languages("russian").is_err());
    assert!(languages("en-").is_err());
}
#[test]
fn migrate_without_enabling_then_roundtrip() {
    let mut cfg: Config = toml::from_str("[hdr]\nauto = true\nenable = '/tmp/enable'").unwrap();
    assert!(!cfg.audio_track.enabled && !cfg.subtitle_track.enabled);
    cfg.audio_track = audio_pref();
    cfg.subtitle_track = sub_pref();
    let other: Config = toml::from_str(&toml::to_string(&cfg).unwrap()).unwrap();
    assert_eq!(other, cfg);
}

#[test]
fn probes_disagree_or_augment_without_losing_source() {
    let ff = json!({"streams":[{"codec_type":"video"},{"index":4,"codec_type":"subtitle","tags":{"title":"Full","language":"ru"}},{"index":6,"codec_type":"subtitle","tags":{"title":"Main","language":"rus"}}]});
    let mi = json!({"media":{"track":[{"@type":"Text","StreamOrder":"4","Title":"Forced"},{"@type":"Text","StreamOrder":"6","Title":"Full"}]}});
    let m = normalize(Path::new("movie.mkv"), 42, &ff, &mi).unwrap();
    let d = subtitle(&m.tracks, &sub_pref());
    assert_eq!(d.index, 6);
    assert!(d.reason.contains("MediaInfo"));
    assert_eq!(m.tracks[1].title, "Main");
}
