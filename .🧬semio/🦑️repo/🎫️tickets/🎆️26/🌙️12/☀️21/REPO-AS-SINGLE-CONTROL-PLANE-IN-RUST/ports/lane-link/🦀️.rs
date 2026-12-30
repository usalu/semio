//! 🔗️ Gives a lane the `node_modules` of the live checkout, where every link that leads into the workspace leads into the lane. A generation folder (the root or a top folder) becomes a real folder of links; a nested package folder gets one link.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::apply::symlink;

const OPAQUE: [&str; 6] = ["node_modules", "target", "dist", "build", ".git", ".cache"];

/// 🙈️ Entries of a generation that are caches of its consumers, and the top folders of the checkout that a lane only mirrors.
static LEFT: LazyLock<(Vec<String>, Vec<String>)> = LazyLock::new(|| {
    let parse = |text: &str| serde_json::from_str::<serde_json::Value>(text).expect("land policy");
    let schema = parse(include_str!("../../🚉️land/🪟️overlay/🧬️schema/🔣️.json"));
    let caches = schema["definitions"]["GeneratedDependencyCache"]["enum"].as_array().into_iter().flatten().filter_map(|name| name.as_str().map(str::to_string)).collect();
    let land = parse(include_str!("../../🚉️land/🔣️.json"));
    let mirrors = land["overlay"]["mirrors"].as_object().into_iter().flatten().map(|(name, _)| name.clone()).chain(["node_modules".to_string()]).collect();
    (caches, mirrors)
});

/// 📇️ The folders of a closure that can hold a `node_modules` link: the root, every top folder and every folder with a `package.json`.
pub fn folders<'a>(paths: impl IntoIterator<Item = &'a String>) -> BTreeSet<String> {
    let mut found = BTreeSet::from([String::new()]);
    for path in paths {
        let Some((folder, name)) = path.rsplit_once('/') else { continue };
        if folder.split('/').any(|part| OPAQUE.contains(&part)) {
            continue;
        }
        found.insert(folder.split('/').next().unwrap_or(folder).to_string());
        if name == "package.json" {
            found.insert(folder.to_string());
        }
    }
    found
}

/// 🎯️ Where a link to the resolved `real` path must lead: the same place of the lane for everything of the workspace, also when the lane does not hold it, so a read fails instead of reaching the live tree.
pub fn target(root: &Path, lane: &Path, real: &Path) -> PathBuf {
    match real.strip_prefix(root) {
        Ok(inside) if inside.components().next().is_some_and(|top| !LEFT.1.iter().any(|name| top.as_os_str() == name.as_str())) => lane.join(inside),
        _ => real.to_path_buf(),
    }
}

/// 🧵️ The text a link at `at` stores: relative inside the lane on Unix, absolute otherwise.
fn literal(lane: &Path, at: &Path, to: PathBuf) -> PathBuf {
    if cfg!(windows) || !to.starts_with(lane) {
        return to;
    }
    let from: Vec<Component<'_>> = at.parent().unwrap_or(lane).components().collect();
    let into: Vec<Component<'_>> = to.components().collect();
    let shared = from.iter().zip(&into).take_while(|(left, right)| left == right).count();
    std::iter::repeat_n(Component::ParentDir, from.len() - shared).chain(into[shared..].iter().copied()).collect()
}

fn remove(at: &Path) -> io::Result<()> {
    match fs::symlink_metadata(at) {
        Ok(found) if found.is_dir() => fs::remove_dir_all(at),
        Ok(_) => fs::remove_file(at).or_else(|_| fs::remove_dir(at)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn place(at: &Path, to: &Path) -> io::Result<usize> {
    if fs::read_link(at).is_ok_and(|held| held == to) {
        return Ok(0);
    }
    remove(at)?;
    symlink(to, at)?;
    Ok(1)
}

/// 🗂️ Makes `own` hold exactly the links of the generation `live`; `scoped` descends once into `@scope` folders.
fn mirror(root: &Path, lane: &Path, live: &Path, own: &Path, scoped: bool) -> io::Result<usize> {
    if fs::symlink_metadata(own).is_ok_and(|held| !held.is_dir()) {
        remove(own)?;
    }
    fs::create_dir_all(own)?;
    let (mut changed, mut wanted) = (0, BTreeSet::<OsString>::new());
    for entry in fs::read_dir(live)? {
        let entry = entry?;
        let name = entry.file_name();
        if LEFT.0.iter().any(|cache| name.as_os_str() == cache.as_str()) {
            continue;
        }
        let (from, at) = (entry.path(), own.join(&name));
        if scoped && name.to_string_lossy().starts_with('@') && from.is_dir() {
            changed += mirror(root, lane, &from, &at, false)?;
        } else {
            let Ok(real) = fs::canonicalize(&from) else { continue };
            changed += place(&at, &literal(lane, &at, target(root, lane, &real)))?;
        }
        wanted.insert(name);
    }
    for entry in fs::read_dir(own)? {
        let entry = entry?;
        if !wanted.contains(&entry.file_name()) {
            remove(&entry.path())?;
            changed += 1;
        }
    }
    Ok(changed)
}

/// 🪢️ Brings the dependency links of a lane to the live checkout and returns how many changed; links that already lead where they must are left alone.
pub fn link(root: &Path, lane: &Path, folders: &BTreeSet<String>, cancelled: &AtomicBool, progress: &mut dyn FnMut(usize, usize)) -> io::Result<usize> {
    let (root, lane) = (fs::canonicalize(root)?, fs::canonicalize(lane)?);
    let mut planned = BTreeMap::new();
    for folder in folders {
        planned.insert(folder.as_str(), !folder.contains('/'));
    }
    let mut changed = 0;
    for (done, (folder, generation)) in planned.iter().enumerate() {
        if cancelled.load(Ordering::Relaxed) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let (live, own) = (root.join(folder).join("node_modules"), lane.join(folder).join("node_modules"));
        if !lane.join(folder).is_dir() {
            continue;
        }
        if *generation && live.is_dir() {
            changed += mirror(&root, &lane, &live, &own, true)?;
        } else if let Ok(real) = fs::canonicalize(&live)
            && fs::symlink_metadata(&live).is_ok_and(|held| held.is_symlink())
        {
            changed += place(&own, &literal(&lane, &own, target(&root, &lane, &real)))?;
        } else if fs::symlink_metadata(&own).is_ok() {
            remove(&own)?;
            changed += 1;
        }
        progress(done + 1, planned.len());
    }
    Ok(changed)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
