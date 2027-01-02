//! VLC 3 accepts zero-based ordinals per type. Require agreement on the
//! underlying order before exposing this for a Matroska file.
use crate::{media::Media, mpv::Selection};
use std::{io, process::Command};

pub fn ordinals(media: &Media, selected: Selection) -> io::Result<Selection> {
    if !media.vlc_tracks {
        return Err(io::Error::other("Unconfirmed VLC track order"));
    }
    let lookup = |sub, index: i32| {
        if index == -1 || (sub && index == -2) {
            return Ok(index);
        }
        media
            .tracks
            .iter()
            .filter(|t| t.sub == sub)
            .position(|t| t.index == Some(i64::from(index)))
            .and_then(|i| i32::try_from(i).ok())
            .ok_or_else(|| io::Error::other("Unknown VLC track"))
    };
    Ok(Selection {
        audio: lookup(false, selected.audio)?,
        subtitle: lookup(true, selected.subtitle)?,
    })
}
pub fn configure(cmd: &mut Command, ordinals: Selection) {
    cmd.args([
        "--no-one-instance",
        "--play-and-exit",
        "--no-loop",
        "--no-repeat",
    ]);
    if ordinals.audio >= 0 {
        cmd.arg("--audio")
            .arg(format!("--audio-track={}", ordinals.audio));
    }
    match ordinals.subtitle {
        -2 => {
            cmd.arg("--no-spu");
        }
        n if n >= 0 => {
            cmd.args(["--spu", "--no-sub-autodetect-file"])
                .arg(format!("--sub-track={n}"));
        }
        _ => (),
    }
}

#[test]
fn match_by_type_and_fail_closed() {
    use serde_json::json;
    let ff = json!({"format":{"format_name":"matroska,webm"},"streams":[
        {"index":0,"codec_type":"video"},{"index":1,"codec_type":"audio","codec_name":"aac"},
        {"index":2,"codec_type":"subtitle","codec_name":"subrip"},{"index":4,"codec_type":"audio","codec_name":"flac"}]});
    let mut mi = json!({"media":{"track":[{"@type":"General","Format":"Matroska"},
        {"@type":"Audio","StreamOrder":"1"},{"@type":"Audio","StreamOrder":"4"},{"@type":"Text","StreamOrder":"2"}]}});
    let make = |mi: &serde_json::Value| {
        crate::media::normalize(std::path::Path::new("movie.mkv"), 500, &ff, mi).unwrap()
    };
    let selected = Selection {
        audio: 4,
        subtitle: 2,
    };
    let s = ordinals(&make(&mi), selected).unwrap();
    assert_eq!((s.audio, s.subtitle), (1, 0));
    mi["media"]["track"][2]["StreamOrder"] = json!("3");
    assert!(ordinals(&make(&mi), selected).is_err());
}
