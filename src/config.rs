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
}
impl Default for Config {
    fn default() -> Self {
        let video = ["mpv", "clapper", "vlc"].map(String::from);
        Self {
            audio: video.clone(),
            video,
            image: ["loupe", "eog", "gimp"].map(String::from),
            hdr: Hdr::default(),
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
        let tmp = root.join(format!(".settings.{}.tmp", std::process::id()));
        let mut f = OpenOptions::new()
            .mode(0o600)
            .create_new(true)
            .write(true)
            .open(&tmp)?;
        let result = (|| {
            f.write_all(
                toml::to_string_pretty(self)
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
