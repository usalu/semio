//! ♻️ Counts and reclaims the shared session's test sandboxes.

use super::{alive, number, physical, rows, text, Environment};
use serde_json::Value;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::UNIX_EPOCH;

static PROTOCOL: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🔣️.json")).expect("test sandbox policy"));
static AUTHORITY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../📦️artifacts/🏗️native-build/💾️storage/🛂️root-capability/🧬️schema/🔣️.json")).expect("native storage authority"));

pub(super) fn protocol() -> &'static Value { &PROTOCOL }

fn age(metadata: &fs::Metadata, time: u64) -> u64 {
    let modified = metadata.modified().ok().and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |modified| u64::try_from(modified.as_millis()).unwrap_or(u64::MAX));
    time.saturating_sub(modified)
}

fn abandoned(pid: Option<u64>, directory_age: u64, heartbeat_age: u64, alive: impl Fn(u64) -> bool) -> bool {
    let layout = &PROTOCOL["layout"];
    match pid {
        Some(pid) => !alive(pid) || heartbeat_age > number(&layout["staleHeartbeatMilliseconds"]),
        None => directory_age > number(&layout["graceMilliseconds"]),
    }
}

fn sandboxes(home: &Path) -> io::Result<Vec<(PathBuf, fs::Metadata)>> {
    let entries = match fs::read_dir(home) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        if !name.to_str().is_some_and(|name| name.len() == 8 && name.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))) { continue; }
        let path = entry.path();
        if let Ok(metadata) = fs::symlink_metadata(&path) {
            if metadata.is_dir() || metadata.file_type().is_symlink() { found.push((path, metadata)); }
        }
    }
    Ok(found)
}

pub(crate) fn count(home: &Path) -> Option<usize> { Some(sandboxes(home).ok()?.len()) }

fn authorized(home: &Path, root: &Path, env: Environment<'_>) -> bool {
    if std::env::var("NODE_ENV").ok().as_deref() != Some(text(&AUTHORITY["runner"]["nodeEnvironment"]))
        && !rows(&AUTHORITY["runner"]["environment"]).iter().any(|name| env(text(name)).is_some_and(|value| !value.is_empty())) { return true; }
    let checkout_partitions = root.join(rows(&AUTHORITY["live"]["partitionParent"]).iter().map(text).collect::<PathBuf>());
    if home.starts_with(checkout_partitions) { return false; }
    let inside = |candidate: PathBuf| home.starts_with(physical(&candidate));
    rows(&AUTHORITY["sandbox"]["environment"]).iter().filter_map(|name| env(text(name))).filter(|value| !value.is_empty())
        .map(PathBuf::from).any(inside)
        || inside(std::env::temp_dir())
        || rows(&AUTHORITY["sandbox"]["temporaryRoots"]).iter().map(text).map(PathBuf::from).any(inside)
        || rows(&AUTHORITY["sandbox"]["checkoutSandboxRoots"]).iter()
            .map(|segments| root.join(rows(segments).iter().map(text).collect::<PathBuf>())).any(inside)
}

#[cfg(target_os = "macos")]
fn detach_images(root: &Path) -> Option<()> {
    use super::ancestry::output;
    use semio_framework_repo_workspace::spawn_command;
    let extensions = ["dmg", "sparseimage", "sparsebundle", "img", "cdr", "iso"];
    let mut directories = vec![root.to_owned()];
    let mut seen = 0;
    let mut scan = false;
    'tree: while let Some(directory) = directories.pop() {
        for entry in fs::read_dir(directory).ok()? {
            let entry = entry.ok()?;
            seen += 1;
            if seen > 20_000 || entry.path().extension().and_then(|value| value.to_str())
                .is_some_and(|value| extensions.iter().any(|extension| value.eq_ignore_ascii_case(extension))) {
                scan = true;
                break 'tree;
            }
            if entry.file_type().ok()?.is_dir() { directories.push(entry.path()); }
        }
    }
    if !scan { return Some(()); }
    let (0, plist) = output(spawn_command("/usr/bin/hdiutil").args(["info", "-plist"]), None)? else { return None };
    let (0, json) = output(spawn_command("/usr/bin/plutil").args(["-convert","json","-o","-","-"]), Some(plist))? else { return None };
    let document: Value = serde_json::from_slice(&json).ok()?;
    let mut images: Vec<_> = document["images"].as_array()?.iter().filter_map(|row| {
        let image = physical(Path::new(row["image-path"].as_str()?));
        if !image.starts_with(root) { return None; }
        let entities = row["system-entities"].as_array()?;
        let mount = entities.iter().find_map(|value| value["mount-point"].as_str());
        let device = mount.or_else(|| entities.first()?["dev-entry"].as_str())?;
        Some((image, device, mount))
    }).collect();
    images.sort_by_key(|(image, _, _)| std::cmp::Reverse(image.components().count()));
    for (_, device, mount) in images {
        if output(spawn_command("/usr/bin/hdiutil").args(["detach",device]), None)?.0 == 0 { continue; }
        let (code, holders) = output(spawn_command("/usr/sbin/lsof").args(["-F","pc","+f","--",mount?]), None)?;
        if code != 1 || !holders.is_empty() { return None; }
        if output(spawn_command("/usr/bin/hdiutil").args(["detach","-force",device]), None)?.0 != 0 { return None; }
    }
    Some(())
}

#[cfg(not(target_os = "macos"))]
fn detach_images(_: &Path) -> Option<()> { Some(()) }

fn release(path: &Path) -> bool {
    if detach_images(path).is_none() { return false; }
    match fs::remove_dir_all(path) {
        Ok(()) => true,
        Err(error) => error.kind() == io::ErrorKind::NotFound,
    }
}

pub(crate) fn reclaim(root: &Path, home: &Path, time: u64, env: Environment<'_>) -> (usize, usize) {
    let metadata = match fs::symlink_metadata(home) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return (0, 0),
        Err(_) => return (0, 1),
    };
    let real = physical(home);
    if !metadata.is_dir() || !authorized(&real, root, env) { return (0, 1); }
    let Ok(sandboxes) = sandboxes(&real) else { return (0, 1) };
    let mut released = 0;
    let mut kept = 0;
    for (path, metadata) in sandboxes {
        let owner = path.join(text(&PROTOCOL["layout"]["owner"]));
        let facts: Option<(Option<u64>, fs::Metadata)> = (|| {
            let record: Value = serde_json::from_slice(&fs::read(&owner).ok()?).ok()?;
            Some((record["pid"].as_u64(), fs::metadata(&owner).ok()?))
        })();
        let directory_age = age(&metadata, time);
        let heartbeat_age = facts.as_ref().map_or(directory_age, |(_, metadata)| age(metadata, time));
        if metadata.is_dir() && abandoned(facts.and_then(|(pid, _)| pid), directory_age, heartbeat_age, alive) && release(&path) {
            released += 1;
        } else {
            kept += 1;
        }
    }
    if kept == 0 {
        if release(&real) { released += 1; } else { kept += 1; }
    }
    (released, kept)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn abandonment_follows_the_neutral_owner_and_heartbeat_vectors() {
        let vectors: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/♻️reclaim.json")).unwrap();
        for row in rows(&vectors) {
            let actual = abandoned(row["pid"].as_u64(), number(&row["directoryAgeMilliseconds"]), number(&row["heartbeatAgeMilliseconds"]), |_| row["alive"] == true);
            assert_eq!(json!(actual), row["abandoned"]);
        }
    }

    #[test]
    fn a_dead_sandbox_releases_while_a_live_sandbox_keeps_the_session_home() {
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let now = super::super::now();
        let home = output.join(format!("sandbox-reclaim-{}-{now}", std::process::id()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(home.clone());
        let owner = text(&PROTOCOL["layout"]["owner"]);
        let dead = home.join("aaaaaaaa");
        let live = home.join("bbbbbbbb");
        fs::create_dir_all(&dead).unwrap();
        fs::create_dir_all(&live).unwrap();
        fs::write(dead.join(owner), json!({"pid":u32::MAX}).to_string()).unwrap();
        fs::write(live.join(owner), json!({"pid":std::process::id()}).to_string()).unwrap();
        let env = |name: &str| (name == "SEMIO_TEST_ARTIFACT_DIR").then(|| output.to_string_lossy().into_owned());
        assert_eq!(count(&home), Some(2));
        assert_eq!(reclaim(&std::env::current_dir().unwrap(), &home, now, &env), (1, 1));
        assert!(!dead.exists());
        assert!(live.exists());
        assert_eq!(reclaim(&std::env::current_dir().unwrap(), &home, now + 4_000_000, &env), (2, 0));
        assert!(!home.exists());
    }
}
