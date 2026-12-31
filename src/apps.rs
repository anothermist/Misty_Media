use crate::{config::home_dir, media::Kind};
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Adapter {
    Mpv,
    Clapper,
    Vlc,
    Desktop,
    Direct,
    Script,
}
#[derive(Debug, Clone)]
pub struct App {
    pub key: String,
    pub name: String,
    pub icon: Option<PathBuf>,
    pub adapter: Adapter,
    pub program: PathBuf,
    pub available: bool,
}

pub fn executable(path: &Path) -> bool {
    path.is_absolute()
        && path
            .metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
pub fn which(bin: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .map(|p| p.join(bin))
        .find(|p| executable(p))
}
fn data_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![];
    if let Ok(home) = home_dir() {
        dirs.push(
            env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .unwrap_or_else(|| home.join(".local/share")),
        );
        dirs.push(home.join(".local/share/flatpak/exports/share"));
    }
    dirs.extend(
        env::split_paths(
            &env::var_os("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into()),
        )
        .filter(|p| p.is_absolute()),
    );
    dirs.push("/var/lib/flatpak/exports/share".into());
    dirs
}
fn icon(name: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    let p = Path::new(name);
    if p.is_absolute() && p.is_file() {
        return Some(p.into());
    }
    if name.is_empty() || name.contains('/') {
        return None;
    }
    for dir in dirs {
        for size in [
            "scalable", "64x64", "48x48", "128x128", "32x32", "256x256", "96x96", "512x512",
        ] {
            let ext = if size == "scalable" { "svg" } else { "png" };
            let file = dir.join(format!("icons/hicolor/{size}/apps/{name}.{ext}"));
            if file.is_file() {
                return Some(file);
            }
        }
        let file = dir.join(format!("pixmaps/{name}.png"));
        if file.is_file() {
            return Some(file);
        }
    }
    None
}
pub fn custom(path: &str) -> App {
    let p = PathBuf::from(path);
    App {
        key: path.into(),
        name: p
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        icon: None,
        adapter: Adapter::Script,
        available: executable(&p),
        program: p,
    }
}
pub fn resolve(apps: &[App], key: &str) -> App {
    if let Some(a) = apps.iter().find(|a| a.key == key) {
        return a.clone();
    }
    if Path::new(key).is_absolute() {
        return custom(key);
    }
    App {
        key: key.into(),
        name: key.trim_start_matches("desktop:").to_string(),
        icon: None,
        adapter: Adapter::Desktop,
        program: PathBuf::new(),
        available: false,
    }
}

pub fn discover(kind: Kind) -> Vec<App> {
    let dirs = data_dirs();
    let mut result = vec![];
    let presets = if kind == Kind::Image {
        [
            ("loupe", "Loupe", "org.gnome.Loupe", Adapter::Direct),
            ("eog", "Image Viewer", "org.gnome.eog", Adapter::Direct),
            ("gimp", "GIMP", "gimp", Adapter::Direct),
        ]
    } else {
        [
            ("mpv", "MPV", "mpv", Adapter::Mpv),
            (
                "clapper",
                "Clapper",
                "com.github.rafostar.Clapper",
                Adapter::Clapper,
            ),
            ("vlc", "VLC", "vlc", Adapter::Vlc),
        ]
    };
    for (bin, label, id, adapter) in presets {
        let found = which(bin);
        result.push(App {
            key: bin.into(),
            name: label.into(),
            icon: icon(id, &dirs).or_else(|| icon(bin, &dirs)),
            adapter,
            available: found.is_some(),
            program: found.unwrap_or_default(),
        })
    }
    let mut seen = HashSet::new();
    let mime = format!("{}/", kind.name().to_lowercase());
    let gio = which("gio").is_some();
    for root in &dirs {
        let Ok(entries) = fs::read_dir(root.join("applications")) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let id = entry.file_name().to_string_lossy().into_owned();
            if !id.ends_with(".desktop")
                || !seen.insert(id.clone())
                || id == "com.github.anothermist.MistyMedia.desktop"
            {
                continue;
            }
            let Ok(data) = fs::read_to_string(&path) else {
                continue;
            };
            let fields: HashMap<_, _> = data
                .lines()
                .map(str::trim)
                .skip_while(|l| *l != "[Desktop Entry]")
                .skip(1)
                .take_while(|l| !l.starts_with('['))
                .filter_map(|l| l.split_once('='))
                .collect();
            let field = |s: &str| fields.get(s).copied().unwrap_or("");
            if field("Type") != "Application"
                || field("Hidden") == "true"
                || field("NoDisplay") == "true"
                || field("Name").is_empty()
                || !field("MimeType").split(';').any(|s| s.starts_with(&mime))
            {
                continue;
            }
            if !field("TryExec").is_empty() && which(field("TryExec")).is_none() {
                continue;
            }
            let bin = field("Exec")
                .split_whitespace()
                .next()
                .and_then(|p| Path::new(p).file_name())
                .unwrap_or_default()
                .to_string_lossy();
            let name = field("Name");
            let image = icon(field("Icon"), &dirs);
            if let Some(item) = result[..3].iter_mut().find(|a| a.key == bin && a.available) {
                if image.is_some() {
                    item.icon = image
                }
                continue;
            }
            result.push(App {
                key: format!("desktop:{id}"),
                name: name.into(),
                icon: image,
                program: path,
                available: gio,
                adapter: Adapter::Desktop,
            });
        }
    }
    result[3..].sort_by_key(|a| a.name.to_lowercase());
    result
}
#[test]
fn unavailable_is_not_a_command() {
    assert!(!resolve(&[], "desktop:missing.desktop").available);
    assert!(!custom("echo dangerous").available);
    assert!(!custom("/unlikely/missing/player").available);
}
