use crate::apps;
use std::{
    io,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileStamp {
    path: PathBuf,
    device: u64,
    inode: u64,
    size: u64,
    changed: (i64, i64),
}
impl FileStamp {
    pub fn read(path: &Path) -> io::Result<Self> {
        let m = path.symlink_metadata()?;
        if !path.is_absolute() || !m.is_file() {
            return Err(io::Error::other(
                "Trash requires a regular file, not a symlink",
            ));
        }
        Ok(Self {
            path: path.to_owned(),
            device: m.dev(),
            inode: m.ino(),
            size: m.len(),
            changed: (m.ctime(), m.ctime_nsec()),
        })
    }
    pub fn verify(&self) -> io::Result<()> {
        if self != &Self::read(&self.path)? {
            return Err(io::Error::other("File changed since inspection"));
        }
        Ok(())
    }
    pub fn trash(&self) -> io::Result<()> {
        let gio = apps::which("gio").ok_or_else(|| io::Error::other("GIO Trash unavailable"))?;
        self.verify()?;
        let out = Command::new(gio)
            .args(["trash", "--"])
            .arg(&self.path)
            .output()?;
        if !out.status.success() {
            return Err(io::Error::other(format!(
                "Trash failed · {}",
                String::from_utf8_lossy(&out.stderr)
            )));
        }
        Ok(())
    }
}

#[test]
fn reject_replaced_missing_and_symlink() {
    use std::fs;
    let root = std::env::temp_dir().join(format!("misty-files-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let p = root.join("a file Ω");
    fs::write(&p, "media").unwrap();
    let stamp = FileStamp::read(&p).unwrap();
    assert!(stamp.verify().is_ok());
    fs::rename(&p, root.join("old")).unwrap();
    assert!(stamp.verify().is_err());
    std::os::unix::fs::symlink(root.join("old"), &p).unwrap();
    assert!(stamp.verify().is_err());
    fs::remove_file(&p).unwrap();
    fs::write(&p, "media").unwrap();
    assert!(stamp.verify().is_err());
    fs::remove_dir_all(root).unwrap();
}
