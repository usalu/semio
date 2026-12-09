//! 🖼️ Retires the images of lanes that are gone: a live lane shard whose lane directory is no longer there, or is mounted with no lane record left, and whose lane is neither claimed nor in use, is detached and its files removed, so every block of the lane returns to the host at once. A busy image refuses the detach and stays. Only the platform with image shards (macOS) has any; elsewhere nothing is retired.
//! @see ../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts
//! @see https://ss64.com/mac/hdiutil.html

use semio_framework_repo_cargo_image_shards as shards;
use semio_framework_repo_cargo_lanes as lanes;
use std::path::{Path, PathBuf};

const CLAIM: &str = "native-image-shards";

/// 📍️ The partition directory that holds the home image of a cache root `u` (`<directory>/<mountDirectory>/u`), none when the root lives elsewhere.
pub fn directory_of(u_root: &Path) -> Option<PathBuf> {
    let mount = u_root.parent()?;
    let (home, name) = (mount.parent()?, shards::protocol()["mountDirectory"].as_str()?);
    (u_root.file_name()? == "u" && mount.file_name()? == name && shards::home_layout(&home.to_string_lossy(), shards::Flavor::host()).image_path().exists()).then(|| home.to_path_buf())
}

/// 🔗️ Whether a path is the mount point of another volume: its device differs from the one of its parent.
pub fn mounted(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let (Ok(own), Some(Ok(above))) = (std::fs::metadata(path), path.parent().map(std::fs::metadata)) else { return false };
        own.dev() != above.dev()
    }
    #[cfg(not(unix))]
    { let _ = path; false }
}

fn detach(layout: &shards::Layout) -> bool {
    if !mounted(&layout.mount_path()) { return true; }
    let Some((program, arguments)) = shards::lifecycle_command("darwin", "detach", &[("mountPoint", layout.mount_point.clone())]) else { return false };
    std::process::Command::new(program).args(arguments).output().is_ok_and(|done| done.status.success()) && !mounted(&layout.mount_path())
}

/// 🗑️ Retires every idle lane image of the cache root `u_root` under the ledger claim and answers the retired ids.
pub fn retire_idle(u_root: &Path, now_ms: u64, cancelled: &dyn Fn() -> bool) -> Vec<String> {
    if !cfg!(target_os = "macos") { return Vec::new() }
    let Some(directory) = directory_of(u_root) else { return Vec::new() };
    let Ok(live) = shards::read_ledger(&directory).and_then(|events| shards::fold(&events)) else { return Vec::new() };
    let locks = u_root.join(semio_framework_repo_cargo_unit_hashes_policy::policy()["headroom"]["locksDirectory"].as_str().expect("locks directory"));
    let mut ledger = None;
    for _ in 0..40 { ledger = lanes::try_claim(&locks, CLAIM, None); if ledger.is_some() || cancelled() { break } std::thread::sleep(std::time::Duration::from_millis(250)); }
    let Some(ledger) = ledger else { return Vec::new() };
    let mut retired = Vec::new();
    for record in live.values().filter(|record| record.root == 0 && !lanes::reserved(&record.key)) {
        if cancelled() { break }
        let (layout, Some(paths)) = (shards::shard_layout(&directory.to_string_lossy(), record, shards::Flavor::host()), lanes::lane_paths(u_root, &record.key)) else { continue };
        if paths.base.exists() && (!mounted(&layout.mount_path()) || paths.metadata.exists()) { continue }
        let Some(claim) = lanes::try_claim(&locks, &format!("lane-{}", record.key), None) else { continue };
        if !lanes::lane_live(&paths) && detach(&layout) {
            let _ = std::fs::remove_dir_all(&layout.directory);
            let _ = std::fs::remove_dir(layout.mount_path());
            if shards::append_event(&directory, &shards::Event::Retired { id: record.id.clone(), at_ms: now_ms as i64 }).is_ok() { retired.push(record.id.clone()); }
        }
        claim.release();
    }
    ledger.release();
    retired
}
