//! 🌱 Materializes a complete new tree before publishing its directory name.

use super::{bounded, error, io, native, validate_relative, Error, ErrorKind, Workspace, SERIAL};
use std::{collections::BTreeMap, io::Write, sync::atomic::Ordering, time::{SystemTime, UNIX_EPOCH}};

type Identity = (u64, u64);

struct Scratch<'a> {
    parent: &'a Workspace,
    name: String,
    identity: Identity,
    tree: Option<Workspace>,
    directories: BTreeMap<String, Identity>,
    files: Vec<(String, Identity)>,
}

impl Drop for Scratch<'_> {
    fn drop(&mut self) {
        let stop = || false;
        let tree = self.tree.take().or_else(|| self.parent.anchored_directory(&self.name, &stop).ok());
        let Some(tree) = tree else { return };
        if tree.root_identity().ok() != Some(self.identity) { return; }
        for (path, identity) in &self.files {
            if tree.entry_facts(path, &stop).ok().flatten().is_some_and(|facts| {
                facts.physical_identity() == *identity && facts.link_count() == 1 && !facts.directory
            }) {
                let _ = native::remove_in(&tree.root, &tree.anchor, path);
            }
        }
        for (path, identity) in self.directories.iter().rev() {
            if tree.anchored_directory(path, &stop).and_then(|directory| directory.root_identity()).ok() == Some(*identity) {
                let _ = native::remove_empty_in(&tree.root, &tree.anchor, path);
            }
        }
        drop(tree);
        let _ = native::remove_empty_in(&self.parent.root, &self.parent.anchor, &self.name);
    }
}

impl Workspace {
    /// 🧺 Publishes a new tree exclusively. Cancellation before publication leaves the destination unallocated.
    #[cfg(any(unix, windows))]
    pub fn publish_new_tree(&self, name: &str, files: &[(&str, &[u8])], cancelled: &dyn Fn() -> bool) -> Result<Self, Error> {
        validate_relative(name)?;
        if name.contains('/') { return Err(error(ErrorKind::InvalidPath, name, "One directory name is required")); }
        let checkpoint = || if cancelled() { Err(error(ErrorKind::Cancelled, name, "Tree preparation cancelled")) } else { Ok(()) };
        checkpoint()?;
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().subsec_nanos()
            ^ std::process::id() ^ SERIAL.fetch_add(1, Ordering::Relaxed) as u32;
        let staging = format!(".p{seed:08x}");
        for (path, _) in files {
            validate_relative(path)?;
            bounded(&self.root.join(name).join(path))?;
            bounded(&self.root.join(&staging).join(path))?;
        }
        native::create_directory_in(&self.root, &self.anchor, &staging).map_err(|failure| io(name, failure))?;
        let tree = self.anchored_directory(&staging, &|| false)?;
        let identity = tree.root_identity()?;
        let mut scratch = Scratch { parent: self, name: staging, identity, tree: Some(tree),
            directories: BTreeMap::new(), files: Vec::new() };
        let tree = scratch.tree.as_ref().expect("prepared tree");
        for &(path, bytes) in files {
            checkpoint()?;
            let parent = path.rsplit_once('/').map_or("", |(parent, _)| parent);
            let mut end = 0;
            for part in parent.split('/').filter(|part| !part.is_empty()) {
                checkpoint()?;
                end += part.len();
                let directory = &parent[..end];
                end += 1;
                if !scratch.directories.contains_key(directory) {
                    native::create_directory_in(&tree.root, &tree.anchor, directory).map_err(|failure| io(path, failure))?;
                    let anchor = tree.anchored_directory(directory, &|| false)?;
                    scratch.directories.insert(directory.to_owned(), anchor.root_identity()?);
                }
            }
            let mut file = native::create_in(&tree.root, &tree.anchor, path, true).map_err(|failure| io(path, failure))?;
            let metadata = native::stamp(&file).map_err(|failure| io(path, failure))?;
            scratch.files.push((path.to_owned(), metadata.identity));
            for chunk in bytes.chunks(16384) {
                checkpoint()?;
                file.write_all(chunk).map_err(|failure| io(path, failure))?;
            }
        }
        checkpoint()?;
        drop(scratch.tree.take());
        native::move_no_replace(&self.root, &self.anchor, &scratch.name, &self.root, &self.anchor, name)
            .map_err(|failure| io(name, failure))?;
        let published = self.anchored_directory(name, &|| false)?;
        if published.root_identity()? != identity {
            return Err(error(ErrorKind::Conflict, name, "Published directory changed identity"));
        }
        Ok(published)
    }
}


#[cfg(test)]
#[path = "🧪️tests/tree.rs"]
mod tests;
