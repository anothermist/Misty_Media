use crate::media::Kind;
use serde::{Deserialize, Serialize};
use std::{
    env,
    fs::{self, OpenOptions},
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Hdr {
    pub auto: bool,
    pub enable: String,
    pub disable: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Config {
    video: [String; 3],
    audio: [String; 3],
    image: [String; 3],
    pub hdr: Hdr,
    pub audio_track: crate::selection::Audio,
    pub subtitle_track: crate::selection::Subtitles,
}
impl Default for Config {
    fn default() -> Self {
        let video = ["mpv", "clapper", "vlc"].map(String::from);
        Self {
            audio: video.clone(),
            video,
            image: ["loupe", "eog", "gimp"].map(String::from),
            hdr: Hdr::default(),
            audio_track: Default::default(),
            subtitle_track: Default::default(),
        }
    }
}
pub fn home_dir() -> io::Result<PathBuf> {
    env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or_else(|| io::Error::other("HOME is unavailable"))
}
pub fn dir() -> io::Result<PathBuf> {
    Ok(match env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
    {
        Some(p) => p,
        None => home_dir()?.join(".config"),
    }
    .join("misty-media"))
}
impl Config {
    pub fn slots(&self, k: Kind) -> &[String; 3] {
        match k {
            Kind::Video => &self.video,
            Kind::Audio => &self.audio,
            Kind::Image => &self.image,
        }
    }
    pub fn set(&mut self, k: Kind, i: usize, v: String) {
        let row = match k {
            Kind::Video => &mut self.video,
            Kind::Audio => &mut self.audio,
            Kind::Image => &mut self.image,
        };
        row[i] = v;
    }
    pub fn load(root: &Path) -> io::Result<Self> {
        match fs::read_to_string(root.join("settings.toml")) {
            Ok(s) => toml::from_str(&s).map_err(io::Error::other),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }
    pub fn save(&self, root: &Path) -> io::Result<()> {
        fs::create_dir_all(root)?;
        // Overlay known fields onto the most recent document. Keep extension
        // tables and values even inside sections managed by this version.
        let path = root.join("settings.toml");
        let mut doc = match fs::read_to_string(&path) {
            Ok(s) => s.parse::<toml::Table>().map_err(io::Error::other)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => toml::Table::new(),
            Err(e) => return Err(e),
        };
        for (key, value) in toml::Table::try_from(self).map_err(io::Error::other)? {
            if let (Some(old), Some(new)) = (
                doc.get_mut(&key).and_then(toml::Value::as_table_mut),
                value.as_table(),
            ) {
                old.extend(new.clone());
            } else {
                doc.insert(key, value);
            }
        }
        let tmp = root.join(format!(".settings.{}.tmp", std::process::id()));
        let mut f = OpenOptions::new()
            .mode(0o600)
            .create_new(true)
            .write(true)
            .open(&tmp)?;
        let result = (|| {
            f.write_all(
                toml::to_string_pretty(&doc)
                    .map_err(io::Error::other)?
                    .as_bytes(),
            )?;
            f.sync_all()?;
            fs::rename(&tmp, root.join("settings.toml"))
        })();
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result
    }
}

#[test]
fn settings_roundtrip() {
    let p = env::temp_dir().join(format!("misty-config-{}", std::process::id()));
    fs::create_dir(&p).unwrap();
    let mut cfg = Config::load(&p).unwrap();
    cfg.set(Kind::Image, 1, "/tmp/Photo ü".into());
    cfg.hdr.enable = "/tmp/HDR on".into();
    cfg.save(&p).unwrap();
    assert_eq!(cfg, Config::load(&p).unwrap());
    fs::write(p.join("settings.toml"), "broken = [").unwrap();
    assert!(Config::load(&p).is_err());
    fs::remove_dir_all(p).unwrap();
}

#[test]
fn retain_unknown_sections_and_keys() {
    let root = env::temp_dir().join(format!("misty-extensions-{}", std::process::id()));
    let _ = fs::create_dir(&root);
    let path = root.join("settings.toml");
    fs::write(
        &path,
        "extra = 7\n[hdr]\nenable = '/tmp/test'\nfuture = true\n[other]\nx = 'keep'",
    )
    .unwrap();
    let mut cfg = Config::load(&root).unwrap();
    cfg.set(Kind::Audio, 0, "other".into());
    cfg.save(&root).unwrap();
    let data = fs::read_to_string(path)
        .unwrap()
        .parse::<toml::Table>()
        .unwrap();
    fs::remove_dir_all(root).unwrap();
    assert_eq!(data["extra"].as_integer(), Some(7));
    assert_eq!(data["hdr"]["future"].as_bool(), Some(true));
    assert_eq!(data["other"]["x"].as_str(), Some("keep"));
}
