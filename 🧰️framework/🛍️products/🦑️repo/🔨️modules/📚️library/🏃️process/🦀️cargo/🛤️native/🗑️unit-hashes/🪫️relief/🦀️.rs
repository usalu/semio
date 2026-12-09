//! 🪫️ The relief of a full image: the clamp a host puts on a mounted image, the right-size and in-place shrink decisions, the host pressure that tells how hard to collect, the backoff of a writer that met a full image and the ballast file that is given back the moment the image is full. Pure rules plus one bounded file helper; the same rules as the TypeScript owner, checked by the same vectors and an independent Python oracle.
//! @see ../🧬️schema/🔣️.json
//! @see ../🧪️tests/🐍️relief.py

use semio_framework_repo_cargo_unit_hashes_policy::policy;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

fn number(name: &str) -> u64 { policy()["relief"][name].as_u64().expect("relief policy number") }

/// 🧊️ What a mounted image holds and reports: its declared capacity, the bytes its filesystem uses and the bytes it reports available (capped by the host).
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Image { pub capacity_bytes: u64, pub used_bytes: u64, pub available_bytes: u64 }

/// 🧊️ The clamp of one image: the free bytes inside, the part the host does not back (`phantom`), whether that exceeds the slack and whether the image is starved of usable space.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Clamp { pub capacity_bytes: u64, pub used_bytes: u64, pub available_bytes: u64, pub inner_free_bytes: u64, pub phantom_bytes: u64, pub clamped: bool, pub starved: bool }

pub fn clamp(image: &Image) -> Clamp {
    let inner = image.capacity_bytes.saturating_sub(image.used_bytes);
    let phantom = inner.saturating_sub(image.available_bytes);
    Clamp { capacity_bytes: image.capacity_bytes, used_bytes: image.used_bytes, available_bytes: image.available_bytes, inner_free_bytes: inner, phantom_bytes: phantom, clamped: phantom > number("slackBytes"), starved: image.available_bytes < number("floorFreeBytes") && inner >= number("floorFreeBytes") + number("slackBytes") }
}

/// 📐️ Whether an image is re-created smaller, and to what: it is clamped and its declaration exceeds the capacity it is sized for by at least one alignment step.
pub fn right_size(capacity_bytes: u64, sized_bytes: u64, clamped: bool) -> (bool, u64) { (clamped && capacity_bytes.saturating_sub(sized_bytes) >= number("alignBytes"), capacity_bytes.min(sized_bytes)) }

/// 📉️ What a clamped image is shrunk in place to: the larger of the capacity it is sized for and twice what it holds (aligned up), never above its declaration; it shrinks only when it is clamped and falls short by at least one alignment step.
pub fn shrink(capacity_bytes: u64, used_bytes: u64, sized_bytes: u64, clamped: bool) -> (bool, u64) {
    let align = number("alignBytes");
    let keep = (used_bytes as u128 * 2).div_ceil(align as u128) as u64 * align;
    let target = capacity_bytes.min(sized_bytes.max(keep));
    (clamped && capacity_bytes.saturating_sub(target) >= align, target)
}

/// 🌡️ How hard the host and the images need collecting now.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Pressure { pub level: String, pub demand_bytes: u64, pub starved: Vec<String> }

/// 🌡️ `critical` below the critical host watermark (nothing new is written), `hard` below the hard watermark or when an image is starved, `soft` below the soft watermark, else `none`; the demand is what the host lacks up to the soft watermark.
pub fn pressure(host_free_bytes: u64, images: &[(String, Image)]) -> Pressure {
    let starved: Vec<String> = images.iter().filter(|(_, image)| clamp(image).starved).map(|(id, _)| id.clone()).collect();
    let level = if host_free_bytes < number("criticalHostFreeBytes") { "critical" } else if host_free_bytes < number("hardHostFreeBytes") || !starved.is_empty() { "hard" } else if host_free_bytes < number("softHostFreeBytes") { "soft" } else { "none" };
    Pressure { level: level.to_owned(), demand_bytes: if level == "none" { 0 } else { number("softHostFreeBytes").saturating_sub(host_free_bytes) }, starved }
}

/// ⏳️ How long a writer waits before its attempt: the last backoff step holds for every later attempt.
pub fn backoff_milliseconds(attempt: u64) -> u64 {
    let steps = policy()["relief"]["backoffMilliseconds"].as_array().expect("backoff steps");
    steps[(attempt.max(1) as usize).min(steps.len()) - 1].as_u64().expect("backoff step")
}

/// 🛟️ Where the ballast of a cache root lives: a file of real bytes that is given back the moment the image is full, so the collector and the admission can still create their claim and record files and free the rest.
pub fn ballast_path(root: &Path) -> PathBuf { root.join(policy()["relief"]["ballastFile"].as_str().expect("ballast file")) }

/// 🆘️ Gives the ballast back; `true` when bytes were freed. Never fails.
pub fn release_ballast(root: &Path) -> bool {
    let path = ballast_path(root);
    let bytes = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
    std::fs::remove_file(&path).is_ok() && bytes > 0
}

/// 🧱️ How a ballast stands after `ensure_ballast`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ballast { Present, Created, Skipped }

/// 🧱️ Keeps the ballast whole while the image has `ballastCreationFreeMultiplier` times its size free, so it never takes the last bytes; `available_bytes` is the free space of the image (None: unknown, skipped). Written next to its place and renamed, so a crash leaves no half ballast.
pub fn ensure_ballast(root: &Path, available_bytes: Option<u64>) -> Ballast {
    use std::io::Write;
    let (path, bytes, chunk) = (ballast_path(root), number("ballastBytes"), number("ballastChunkBytes"));
    if std::fs::metadata(&path).is_ok_and(|meta| meta.len() >= bytes) { return Ballast::Present; }
    if available_bytes.is_none_or(|free| free < bytes * number("ballastCreationFreeMultiplier")) { return Ballast::Skipped; }
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    let written = (|| -> std::io::Result<()> {
        let mut file = std::fs::File::create(&temporary)?;
        let block = vec![0x5au8; chunk as usize];
        let mut done = 0;
        while done < bytes { let step = chunk.min(bytes - done); file.write_all(&block[..step as usize])?; done += step; }
        file.sync_all()?;
        std::fs::rename(&temporary, &path)
    })();
    if written.is_err() { let _ = std::fs::remove_file(&temporary); return Ballast::Skipped; }
    Ballast::Created
}
