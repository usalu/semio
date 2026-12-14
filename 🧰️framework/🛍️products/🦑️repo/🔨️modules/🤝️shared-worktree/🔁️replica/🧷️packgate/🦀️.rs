//! 🧷️ The pack gate of a replica (and, in `loose`, the drain of loose objects a kept pack holds): a pack the fleet does not hold, that the consolidator did not authorise, stays on its machine (never scanned, never published, its deletion never published); the same rules as the TypeScript gate, checked against the shared membership cases.
//! @see ./🟦️.ts
//! @see ./🧪️tests/🦀️.rs

use serde_json::Value;
use std::{fs, io, path::Path};

/// 🧷️ The directory of packs below the worktree root, with the trailing slash.
pub const PACK_DIRECTORY: &str = ".git/objects/pack/";

const EXTENSIONS: [&str; 7] = ["pack", "idx", "rev", "mtimes", "bitmap", "keep", "promisor"];

/// 🔏️ The stems the replica may publish and the stems (or `multi-pack-index`) whose deletion it may publish.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Authorisation { pub publish: Vec<String>, pub retire: Vec<String> }

/// 🔬️ Splits a worktree-relative path of the pack directory into stem and extension; `multi-pack-index` and its derived files have the stem `multi-pack-index`; `None` for other paths and unknown names.
pub fn pack_parts(path: &str) -> Option<(String, String)> {
    let name = path.strip_prefix(PACK_DIRECTORY)?;
    if name.is_empty() || name.contains('/') { return None; }
    if name == "multi-pack-index" || name.starts_with("multi-pack-index-") { return Some(("multi-pack-index".to_owned(), name.rsplit('.').next().unwrap_or(name).to_owned())); }
    let dot = name.rfind('.').filter(|dot| *dot > 0)?;
    let extension = &name[dot + 1..];
    (EXTENSIONS.contains(&extension) && !name.starts_with("tmp_") && !name.starts_with('.')).then(|| (name[..dot].to_owned(), extension.to_owned()))
}

/// 🔏️ Reads `.git/semio-packs.json` of a worktree; absent or unreadable means nothing is authorised.
pub fn read_authorisation(worktree: &Path) -> Authorisation {
    let Ok(text) = fs::read_to_string(worktree.join(".git").join("semio-packs.json")) else { return Authorisation::default() };
    let Ok(value) = serde_json::from_str::<Value>(&text) else { return Authorisation::default() };
    if value["version"].as_u64() != Some(1) { return Authorisation::default(); }
    let keys = |name: &str| value[name].as_object().map(|table| table.keys().cloned().collect()).unwrap_or_default();
    Authorisation { publish: keys("publish"), retire: keys("retire") }
}

/// 🚫️ Tells whether a path of the pack directory or of `.git/objects/info` stays on this machine: unknown names, every `multi-pack-index`, and every pack whose `.pack` the fleet does not hold (`known`) unless the consolidator authorised its publication, as long as the fleet holds packs at all (`fleet_has_packs`).
pub fn pack_local(path: &str, known: &dyn Fn(&str) -> bool, fleet_has_packs: &dyn Fn() -> bool, authorisation: &Authorisation) -> bool {
    if path.starts_with(".git/objects/info/") { return true; }
    if !path.starts_with(PACK_DIRECTORY) { return false; }
    let Some((stem, _)) = pack_parts(path) else { return true };
    if stem == "multi-pack-index" { return true; }
    if known(&format!("{PACK_DIRECTORY}{stem}.pack")) { return false; }
    if authorisation.publish.contains(&stem) { return false; }
    fleet_has_packs()
}

/// 🗑️ Tells whether the deletion of an object path may be published: a path below `.git/objects/` only when it is a pack file whose stem the consolidator authorised to retire.
pub fn retire_allowed(path: &str, authorisation: &Authorisation) -> bool {
    if !path.starts_with(".git/objects/") { return true; }
    pack_parts(path).is_some_and(|(stem, _)| authorisation.retire.contains(&stem))
}

#[path = "🪨️loose/🦀️.rs"]
pub mod loose;
#[path = "🧾️objectsum/🦀️.rs"]
pub mod objectsum;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

/// 📇️ The object ids of a git pack index (version 2, 20 byte ids) in its sorted order.
pub fn idx_names(path: &Path) -> io::Result<Vec<[u8; 20]>> {
    use std::io::Read;
    let mut reader = io::BufReader::new(fs::File::open(path)?);
    let mut head = [0u8; 8];
    reader.read_exact(&mut head)?;
    if head != [0xff, b't', b'O', b'c', 0, 0, 0, 2] { return Err(io::ErrorKind::InvalidData.into()); }
    let mut fanout = [0u8; 1024];
    reader.read_exact(&mut fanout)?;
    let count = u32::from_be_bytes([fanout[1020], fanout[1021], fanout[1022], fanout[1023]]) as usize;
    let mut names = Vec::with_capacity(count);
    for _ in 0..count { let mut id = [0u8; 20]; reader.read_exact(&mut id)?; names.push(id); }
    Ok(names)
}
