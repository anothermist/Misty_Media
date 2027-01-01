use serde_json::Value;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Video,
    Audio,
    Image,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Video => "Video",
            Self::Audio => "Audio",
            Self::Image => "Image",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Range {
    #[default]
    Unknown,
    Sdr,
    Pq,
    Hdr10,
    Plus,
    Hlg,
    Dolby,
}
impl Range {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unknown => "Unknown",
            Self::Sdr => "SDR",
            Self::Pq => "HDR · PQ",
            Self::Hdr10 => "HDR10",
            Self::Plus => "HDR10+",
            Self::Hlg => "HLG",
            Self::Dolby => "Dolby Vision",
        }
    }
    pub fn hdr(self) -> bool {
        !matches!(self, Self::Sdr | Self::Unknown)
    }
}

#[derive(Debug)]
pub struct Media {
    pub kind: Kind,
    pub class: String,
    pub pixels: String,
    pub range: Range,
    pub codec: String,
    pub fps: String,
    pub depth: String,
    pub duration: String,
    pub size: String,
    pub details: Vec<(String, String, String)>,
    pub tracks: Vec<Track>,
    pub vlc_tracks: bool,
    pub notes: Vec<String>,
    pub preview: Option<image::RgbaImage>,
}
#[derive(Debug, Default)]
pub struct Evidence {
    pub default: bool,
    pub forced: bool,
    pub sdh: bool,
    pub commentary: bool,
    pub description: bool,
    pub alternate_title: String,
    pub title_source: &'static str,
    pub forced_source: &'static str,
}
#[derive(Debug, Default)]
pub struct Track {
    pub evidence: Evidence,
    pub index: Option<i64>,
    pub sub: bool,
    pub language: String,
    pub title: String,
    pub codec: String,
    pub channels: String,
    pub sample: String,
    pub bitrate: String,
    pub flags: String,
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], |v| v.as_slice())
}
fn val(v: &Value) -> String {
    match v {
        Value::String(s) if !matches!(s.as_str(), "unknown" | "N/A" | "unspecified" | "0/0") => {
            s.chars().take(512).collect()
        }
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}
fn first(values: &[&Value]) -> String {
    values
        .iter()
        .map(|v| val(v))
        .find(|s| !s.is_empty())
        .unwrap_or_default()
}
fn num(s: &str) -> Option<f64> {
    let (n, d) = s.split_once('/').unwrap_or((s, "1"));
    Some(n.parse::<f64>().ok()? / d.parse::<f64>().ok()?).filter(|n| n.is_finite() && *n > 0.)
}
fn rate(s: &str) -> String {
    num(s)
        .map(|v| format!("{:.0} kb/s", v / 1000.))
        .unwrap_or_default()
}
pub fn time(n: f64) -> String {
    if !n.is_finite() || n < 0. {
        return "—".into();
    }
    let s = n as u64;
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}
fn size(bytes: u64) -> String {
    let mut n = bytes as f64;
    for unit in ["B", "KiB", "MiB", "GiB", "TiB"] {
        if n < 1024. || unit == "TiB" {
            return format!("{n:.2} {unit}");
        }
        n /= 1024.;
    }
    unreachable!()
}
fn class(w: u32, h: u32) -> &'static str {
    if w == 0 || h == 0 {
        return "";
    }
    match (w.max(h), w.min(h)) {
        (7680.., _) | (_, 4320..) => "8K",
        (3840.., _) | (_, 2160..) => "UHD",
        (2560.., _) | (_, 1440..) => "QHD",
        (1920.., _) | (_, 1080..) => "FHD",
        (1280.., _) | (_, 720..) => "HD",
        _ => "SD",
    }
}
fn dynamic_range(v: &Value, m: &Value) -> Range {
    let info = format!(
        "{} {} {} {}",
        val(&m["HDR_Format"]),
        val(&m["HDR_Format_Compatibility"]),
        val(&m["HDR_Format_String"]),
        v["side_data_list"]
    )
    .to_ascii_lowercase();
    let tr = first(&[&v["color_transfer"], &m["transfer_characteristics"]]).to_ascii_lowercase();
    if info.contains("dolby vision") || info.contains("dovi") {
        Range::Dolby
    } else if info.contains("hdr10+") || info.contains("2094-40") || info.contains("2094 app 4") {
        Range::Plus
    } else if tr.contains("hlg") || tr == "arib-std-b67" {
        Range::Hlg
    } else if info.contains("hdr10") {
        Range::Hdr10
    } else if tr.contains("2084") || tr == "pq" {
        Range::Pq
    } else if matches!(
        tr.as_str(),
        "bt709"
            | "bt.709"
            | "iec61966-2-1"
            | "srgb"
            | "smpte170m"
            | "bt470bg"
            | "gamma22"
            | "gamma28"
    ) {
        Range::Sdr
    } else {
        Range::Unknown
    }
}
impl Media {
    fn row(&mut self, group: &str, label: &str, value: impl Into<String>) {
        let s = value.into();
        if !s.is_empty() && self.details.len() < 512 {
            self.details.push((
                group.to_owned(),
                label.to_owned(),
                s.replace(['\n', '\r', '\t'], " "),
            ))
        }
    }
    pub fn tags(&mut self, group: &str, data: &Value) {
        if let Some(map) = data.as_object() {
            for (k, v) in map {
                if k != "SourceFile" {
                    self.row(group, k, val(v))
                }
            }
        }
    }
}
fn track(f: &Value, m: &Value, sub: bool) -> Track {
    let flag = |key: &str, field: &str| f["disposition"][key] == 1 || m[field] == "Yes";
    let title = val(&f["tags"]["title"]);
    let other = val(&m["Title"]);
    let evidence = Evidence {
        default: flag("default", "Default"),
        forced: flag("forced", "Forced"),
        sdh: flag("hearing_impaired", "HearingImpaired"),
        commentary: flag("comment", "Commentary"),
        description: flag("visual_impaired", "VisualImpaired")
            || f["disposition"]["descriptions"] == 1,
        title_source: if !title.is_empty() {
            "ffprobe"
        } else if !other.is_empty() {
            "MediaInfo"
        } else {
            ""
        },
        forced_source: if f["disposition"]["forced"] == 1 {
            "ffprobe"
        } else if m["Forced"] == "Yes" {
            "MediaInfo"
        } else {
            ""
        },
        alternate_title: if !title.is_empty() && title != other {
            other
        } else {
            String::new()
        },
    };
    let flags = [
        (evidence.default, "Default"),
        (evidence.forced, "Forced"),
        (evidence.sdh, "SDH"),
        (evidence.commentary, "Commentary"),
        (evidence.description, "AD"),
    ]
    .into_iter()
    .filter_map(|(yes, label)| yes.then_some(label))
    .collect::<Vec<_>>();
    Track {
        evidence,
        index: f["index"].as_i64(),
        sub,
        language: first(&[&f["tags"]["language"], &m["Language"]]),
        title: first(&[&f["tags"]["title"], &m["Title"]]),
        codec: first(&[&f["codec_name"], &m["Format"]]).to_uppercase(),
        channels: first(&[&f["channel_layout"], &f["channels"], &m["Channels"]]),
        sample: num(&first(&[&f["sample_rate"], &m["SamplingRate"]]))
            .map(|n| format!("{} kHz", n / 1000.))
            .unwrap_or_default(),
        bitrate: rate(&first(&[&f["bit_rate"], &f["tags"]["BPS"], &m["BitRate"]])),
        flags: flags.join(" · "),
    }
}

pub fn normalize(path: &Path, bytes: u64, ff: &Value, mi: &Value) -> Result<Media, String> {
    let streams = list(&ff["streams"]);
    let tracks = list(&mi["media"]["track"]);
    let find = |t: &str| {
        tracks
            .iter()
            .find(|x| x["@type"] == t)
            .unwrap_or(&Value::Null)
    };
    let g = find("General");
    let fmt = &ff["format"];
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    let pics = matches!(
        ext.as_str(),
        "png"
            | "gif"
            | "webp"
            | "jpeg"
            | "jpg"
            | "avif"
            | "heic"
            | "heif"
            | "bmp"
            | "tif"
            | "tiff"
            | "jxl"
            | "svg"
    );
    let videos = streams
        .iter()
        .filter(|x| x["codec_type"] == "video" && x["disposition"]["attached_pic"] != 1)
        .collect::<Vec<_>>();
    let video = videos
        .iter()
        .copied()
        .find(|v| v["disposition"]["default"] == 1)
        .or(videos.first().copied())
        .unwrap_or(&Value::Null);
    let has_audio = streams.iter().any(|f| f["codec_type"] == "audio") || !find("Audio").is_null();
    let kind = if !find("Image").is_null() && find("Video").is_null() && !has_audio
        || (pics && !video.is_null() && !has_audio)
        || val(&fmt["format_name"]).ends_with("_pipe")
    {
        Kind::Image
    } else if !video.is_null() || (!find("Video").is_null() && streams.is_empty()) {
        Kind::Video
    } else if has_audio {
        Kind::Audio
    } else {
        return Err("No supported media streams found".into());
    };
    let mut counts = std::collections::HashMap::new();
    for i in streams.iter().filter_map(|f| f["index"].as_i64()) {
        *counts.entry(i).or_insert(0usize) += 1;
    }
    let valid = |i: &i64| (0..=i32::MAX as i64).contains(i) && counts.get(i) == Some(&1);
    let assoc = |f: &Value, t: &str| {
        let Some(index) = f["index"].as_i64().filter(valid) else {
            return &Value::Null;
        };
        let mut matched = tracks
            .iter()
            .filter(|x| x["@type"] == t && val(&x["StreamOrder"]).parse::<i64>() == Ok(index));
        match (matched.next(), matched.next()) {
            (Some(one), None) => one,
            _ => &Value::Null,
        }
    };
    let mt = if kind == Kind::Image {
        "Image"
    } else {
        "Video"
    };
    let mv = if videos.len() <= 1 {
        find(mt)
    } else {
        assoc(video, mt)
    };
    let pick = |k: &str, key: &str| first(&[&video[k], &mv[key]]);
    let w = pick("width", "Width").parse().unwrap_or(0);
    let h = pick("height", "Height").parse().unwrap_or(0);
    let pixels = if w > 0 && h > 0 {
        format!("{w} × {h}")
    } else {
        String::new()
    };
    let duration = if kind != Kind::Image {
        num(&first(&[&fmt["duration"], &g["Duration"]]))
            .map(time)
            .unwrap_or_default()
    } else {
        String::new()
    };
    let fps = if kind == Kind::Video {
        num(&first(&[
            &video["avg_frame_rate"],
            &mv["FrameRate"],
            &video["r_frame_rate"],
        ]))
        .map(|f| format!("{f:.3}"))
        .unwrap_or_default()
    } else {
        String::new()
    };
    let mut rows = vec![];
    for f in streams {
        let sub = f["codec_type"] == "subtitle";
        if sub || f["codec_type"] == "audio" {
            rows.push(track(f, assoc(f, if sub { "Text" } else { "Audio" }), sub))
        }
    }
    if streams.is_empty() {
        for t in tracks {
            if t["@type"] == "Audio" || t["@type"] == "Text" {
                rows.push(track(&Value::Null, t, t["@type"] == "Text"))
            }
        }
    }
    for row in &mut rows {
        row.index = row.index.filter(valid);
    }
    rows.sort_by_key(|t| t.sub);
    let codec = if kind == Kind::Audio {
        rows.first().map(|r| r.codec.clone()).unwrap_or_default()
    } else {
        pick("codec_name", "Format").to_uppercase()
    };
    let depth = first(&[
        &video["bits_per_raw_sample"],
        &mv["BitDepth"],
        &mv["BitDepth_Stored"],
    ]);
    let depth = if num(&depth).is_some() {
        format!("{depth} bit")
    } else {
        String::new()
    };
    // A missing, reordered or unidentified stream could shift VLC ordinals.
    let order_matches = |sub: bool, name: &str| {
        let expected = tracks
            .iter()
            .filter(|t| t["@type"] == name)
            .map(|t| val(&t["StreamOrder"]).parse::<i64>().ok());
        rows.iter()
            .filter(|t| t.sub == sub)
            .map(|t| t.index)
            .eq(expected)
    };
    let vlc_tracks = g["Format"] == "Matroska"
        && val(&fmt["format_name"]).split(',').any(|v| v == "matroska")
        && !rows.is_empty()
        && rows
            .iter()
            .all(|t| t.index.is_some() && !t.codec.is_empty())
        && order_matches(false, "Audio")
        && order_matches(true, "Text");
    let mut data = Media {
        vlc_tracks,
        kind,
        class: class(w, h).into(),
        pixels,
        range: if kind == Kind::Audio {
            Range::Unknown
        } else {
            dynamic_range(video, mv)
        },
        codec,
        fps,
        depth,
        duration,
        size: size(bytes),
        details: vec![],
        tracks: rows,
        notes: vec![],
        preview: None,
    };
    data.row(
        "General",
        "Filename",
        path.file_name().unwrap_or_default().to_string_lossy(),
    );
    data.row(
        "General",
        "Container",
        first(&[&g["Format"], &fmt["format_long_name"], &fmt["format_name"]]),
    );
    data.row(
        "General",
        "Size",
        format!("{}   ·   {bytes} bytes", data.size),
    );
    data.row("General", "Duration", data.duration.clone());
    data.row(
        "General",
        "Overall bitrate",
        rate(&first(&[&fmt["bit_rate"], &g["OverallBitRate"]])),
    );
    data.row(
        "General",
        "Created",
        first(&[
            &fmt["tags"]["creation_time"],
            &g["Encoded_Date"],
            &g["Recorded_Date"],
        ]),
    );
    if kind != Kind::Audio {
        let pix = val(&video["pix_fmt"]);
        for (label, value) in [
            ("Codec", data.codec.clone()),
            ("Profile", pick("profile", "Format_Profile")),
            ("Resolution", data.pixels.clone()),
            (
                "Aspect ratio",
                pick("display_aspect_ratio", "DisplayAspectRatio"),
            ),
            ("Frame rate", data.fps.clone()),
            ("Bitrate", rate(&pick("bit_rate", "BitRate"))),
            ("Bit depth", data.depth.clone()),
            ("Pixel format", pix.clone()),
            ("Chroma", val(&mv["ChromaSubsampling"])),
            ("Primaries", pick("color_primaries", "colour_primaries")),
            (
                "Transfer",
                pick("color_transfer", "transfer_characteristics"),
            ),
            ("Matrix", pick("color_space", "matrix_coefficients")),
            ("Range", pick("color_range", "colour_range")),
            ("HDR format", val(&mv["HDR_Format"])),
            ("HDR compatibility", val(&mv["HDR_Format_Compatibility"])),
            (
                "Mastering luminance",
                val(&mv["MasteringDisplay_Luminance"]),
            ),
            ("MaxCLL", val(&mv["MaxCLL"])),
            ("MaxFALL", val(&mv["MaxFALL"])),
        ] {
            data.row(kind.name(), label, value)
        }
        if kind == Kind::Image {
            let alpha = if pix.starts_with("rgba")
                || pix.starts_with("yuva")
                || matches!(pix.as_str(), "bgra" | "argb" | "ya8")
            {
                "Present"
            } else if matches!(
                pix.as_str(),
                "rgb24" | "bgr24" | "gray" | "yuvj420p" | "yuvj444p"
            ) {
                "Absent"
            } else {
                "Unknown"
            };
            data.row("Image", "Alpha channel", alpha);
            data.row(
                "Image",
                "Color profile",
                first(&[&mv["colour_description"], &mv["ICC_Profile"]]),
            );
        }
        for s in list(&video["side_data_list"]) {
            data.tags("Side data", s)
        }
        data.tags("Stream tags", &video["tags"]);
    }
    data.tags("Metadata", &fmt["tags"]);
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn resolutions() {
        for (w, h, s) in [
            (640, 480, "SD"),
            (1280, 720, "HD"),
            (1080, 1920, "FHD"),
            (2560, 1440, "QHD"),
            (3840, 1600, "UHD"),
            (7680, 4320, "8K"),
            (0, 0, ""),
        ] {
            assert_eq!(class(w, h), s)
        }
    }
    #[test]
    fn distinguish_formats() {
        for (tr, meta, r) in [
            ("bt709", "", Range::Sdr),
            ("arib-std-b67", "", Range::Hlg),
            ("smpte2084", "", Range::Pq),
            ("pq", "HDR10", Range::Hdr10),
            ("", "HDR10+", Range::Plus),
            ("", "Dolby Vision / HDR10", Range::Dolby),
            ("", "", Range::Unknown),
        ] {
            assert_eq!(
                dynamic_range(
                    &json!({"color_transfer":tr,"color_primaries":"bt2020","bits_per_raw_sample":"10"}),
                    &json!({"HDR_Format":meta})
                ),
                r
            )
        }
    }
    #[test]
    fn ignore_cover_and_match_stream_order() {
        let ff = json!({"streams":[{"codec_type":"video","disposition":{"attached_pic":1}},{"codec_type":"audio","index":4}]});
        let mi = json!({"media":{"track":[{"@type":"Audio","StreamOrder":"4","ID":"19","Language":"de"}]}});
        let m = normalize(Path::new("café 1.m4a"), 25, &ff, &mi).unwrap();
        assert_eq!(m.kind, Kind::Audio);
        assert_eq!(m.tracks[0].index, Some(4));
        assert_eq!(m.tracks[0].language, "de");
        assert!(!m.range.hdr());
    }
    #[test]
    fn fallback_and_invalid() {
        let mi = json!({"media":{"track":[{"@type":"Audio","ID":"12","Format":"AAC"}]}});
        let m = normalize(Path::new("one"), 1, &Value::Null, &mi).unwrap();
        assert_eq!(m.tracks[0].index, None);
        assert!(normalize(Path::new("one"), 1, &Value::Null, &Value::Null).is_err());
    }
}

#[test]
fn ambiguous_streams_are_not_selectable() {
    let ff = serde_json::json!({"streams":[{"codec_type":"audio","index":4},{"codec_type":"audio","index":4},{"codec_type":"audio","index":-2},{"codec_type":"audio","index":3000000000_i64}]});
    let m = normalize(Path::new("file.mka"), 50, &ff, &Value::Null).unwrap();
    assert!(m.tracks.iter().all(|t| t.index.is_none()));
}
