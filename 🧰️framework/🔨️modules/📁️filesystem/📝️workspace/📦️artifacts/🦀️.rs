//! 📦️ Publishes generated artifacts using the workspace's physical directory handles.

use super::{bounded, error, io, native, validate_relative, Error, ErrorKind, Workspace, SERIAL};
use std::io::{ErrorKind as IoError, Write};
use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(any(unix, windows))]
#[path = "tree.rs"]
mod tree;

impl Workspace {
    /// 🛠️ Stages every generated file before making any destination visible. Each replacement is atomic.
    pub fn publish_artifacts(&self, files: &[(&str, &[u8])], cancelled: &dyn Fn() -> bool) -> Result<(), Error> {
        let checkpoint = |path: &str| if cancelled() {
            Err(error(ErrorKind::Cancelled, path, "Artifact generation cancelled before publication"))
        } else { Ok(()) };
        let open = |path: &str| native::open_in(&self.root, &self.anchor, path);
        let id = format!(".stage-{:x}-{:x}-{:x}", std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos(),
            SERIAL.fetch_add(1, Ordering::Relaxed));
        let mut staged = Vec::new();
        let result = (|| {
            for (index, &(path, body)) in files.iter().enumerate() {
                checkpoint(path)?;
                validate_relative(path)?;
                bounded(&self.root.join(path))?;
                let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
                let mut dir = String::new();
                for part in parent.split('/').filter(|part| !part.is_empty()) {
                    if !dir.is_empty() { dir.push('/'); }
                    dir.push_str(part);
                    if let Err(failure) = native::create_artifact_directory(&self.root, &self.anchor, &dir) {
                        if failure.kind() != IoError::AlreadyExists { return Err(io(path, failure)); }
                    }
                    if !open(&dir).and_then(|file| file.metadata()).map_err(|e| io(path, e))?.is_dir() {
                        return Err(error(ErrorKind::Boundary, path, "Physical artifact parent required"));
                    }
                }
                let destination_root = self.root.join(parent);
                let anchor = open(parent).map_err(|e| io(path, e))?;
                let exists = match native::open_in(&destination_root, &anchor, name).and_then(|file| file.metadata()) {
                    Ok(stat) if stat.is_file() => true,
                    Ok(_) => return Err(error(ErrorKind::NotFile, path, "Regular artifact file required")),
                    Err(failure) if failure.kind() == IoError::NotFound => false,
                    Err(failure) => return Err(io(path, failure)),
                };
                let stage = format!("{id}-{index}");
                let backup = format!("{stage}.old");
                bounded(&destination_root.join(&backup))?;
                let mut file = native::create_artifact(&destination_root, &anchor, &stage).map_err(|e| io(path, e))?;
                staged.push((path, name, destination_root, anchor, stage, backup, exists));
                for chunk in body.chunks(16384) {
                    checkpoint(path)?;
                    file.write_all(chunk).map_err(|e| io(path, e))?;
                }
                file.sync_all().map_err(|e| io(path, e))?;
            }
            checkpoint("")?;
            for (path, name, root, anchor, stage, backup, exists) in &staged {
                let replace = || {
                    let stat = native::open_in(root, anchor, name).and_then(|file| file.metadata()).map_err(|e| io(path, e))?;
                    if !stat.is_file() { return Err(error(ErrorKind::NotFile, path, "Regular artifact file required")); }
                    native::publish(root, anchor, name, root, anchor, stage, backup).map_err(|e| io(path, e))?;
                    Ok(())
                };
                if *exists {
                    replace()?;
                } else {
                    match native::move_no_replace(root, anchor, stage, root, anchor, name) {
                        Ok(()) => native::sync_parents(root, anchor, stage, root, anchor, name).map_err(|e| io(path, e))?,
                        Err(failure) if failure.kind() == IoError::AlreadyExists => replace()?,
                        Err(failure) => return Err(io(path, failure)),
                    }
                }
            }
            Ok(())
        })();
        for (_, _, root, anchor, stage, backup, _) in staged {
            let _ = native::remove_in(&root, &anchor, &stage);
            let _ = native::remove_in(&root, &anchor, &backup);
        }
        result
    }
}
