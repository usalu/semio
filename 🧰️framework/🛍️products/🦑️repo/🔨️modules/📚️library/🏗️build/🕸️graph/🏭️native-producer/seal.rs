//! 🔏️ Builds one graph as the documents of a content-addressed generation (stored-block brotli fragments, binary fact index, manifest) and seals them into a plain generation directory.
//! @see ../🕰️generations/🧬️schema/🔣️.json

use super::assembly;
use super::policy::POLICY;
use super::{Error, facts, parallel};
use semio_framework_hash::sha256_hex;
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use std::io;
use std::path::Path;

/// 💾️ Writes a file through a sibling temporary and a rename.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_atomic_if(path, bytes, || true).map(|_| ())
}

fn write_atomic_if(path: &Path, bytes: &[u8], publish: impl FnOnce() -> bool) -> io::Result<bool> {
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
    let temporary = path.with_extension(format!("{}.{}.tmp", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos())));
    std::fs::write(&temporary, bytes)?;
    if !publish() {
        let _ = std::fs::remove_file(&temporary);
        return Ok(false);
    }
    std::fs::rename(&temporary, path).inspect_err(|_| { let _ = std::fs::remove_file(&temporary); })?;
    Ok(true)
}

fn checkpoint(cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), Error> {
    if cancelled() { Err(Error::Cancelled) } else { Ok(()) }
}

pub(super) fn write_pointer(directory: &Path, bytes: &[u8], cancelled: &(dyn Fn() -> bool + Sync)) -> Result<(), Error> {
    checkpoint(cancelled)?;
    if write_atomic_if(&directory.join(POINTER), bytes, || !cancelled())? { Ok(()) } else { Err(Error::Cancelled) }
}

/// 🗜️ Encodes bytes as a valid brotli stream made only of uncompressed meta-blocks.
pub fn stored_brotli(bytes: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8];
    let mut bits = 1usize;
    let push = |out: &mut Vec<u8>, bits: &mut usize, value: u32, width: usize| {
        for shift in 0..width {
            if *bits % 8 == 0 { out.push(0); }
            let last = out.len() - 1;
            out[last] |= (((value >> shift) & 1) as u8) << (*bits % 8);
            *bits += 1;
        }
    };
    for block in bytes.chunks(POLICY.stored_block_bytes.min(65536)) {
        push(&mut out, &mut bits, 0, 3);
        push(&mut out, &mut bits, (block.len() - 1) as u32, 16);
        push(&mut out, &mut bits, 1, 1);
        bits = bits.div_ceil(8) * 8;
        out.extend_from_slice(block);
        bits += block.len() * 8;
    }
    push(&mut out, &mut bits, 3, 2);
    out
}

/// 🧾️ The authored description of one project owner.
pub struct Owner { pub name: String, pub root: String, pub targets: Vec<String>, pub node: Value, pub project: Value, pub edges: Vec<Value>, pub config: Option<String>, pub facts: Vec<(String, String)> }

/// 🔏️ Everything one generation is made of.
pub struct Sealing { pub identity: String, pub registry_source: Option<String>, pub implementation: String, pub env: String, pub membership: String, pub owners: Vec<Owner>, pub global: Value, pub unavailable: Vec<Value> }

/// 🔏️ The outcome of a sealing.
pub struct Sealed { pub generation: u64, pub manifest: String, pub unchanged: bool, pub manifest_document: Value }

/// 📄️ One content-addressed document of a generation: the directory below `generations`, its file name, its bytes and the member kind.
pub struct Leaf { pub directory: &'static str, pub name: String, pub bytes: Vec<u8>, pub kind: &'static str }

/// 📚️ The documents of one built generation and its manifest before the generation number and the parent are known.
pub struct Built { pub leaves: Vec<Leaf>, pub manifest: Value }

pub(crate) const FRAGMENTS: &str = "o";
pub(crate) const MANIFESTS: &str = "m";
pub(crate) const INDEXES: &str = "x";
pub(crate) const POINTER: &str = "current.json";

fn leaf(directory: &'static str, kind: &'static str, suffix: &str, bytes: Vec<u8>) -> (String, Leaf) {
    let digest = sha256_hex(&bytes);
    (digest.clone(), Leaf { directory, name: format!("{digest}{suffix}"), bytes, kind })
}

fn fragment(document: &Value) -> io::Result<(String, Leaf)> { Ok(leaf(FRAGMENTS, "generation-fragment", ".json.br", stored_brotli(&serde_json::to_vec(document)?))) }

fn owner_leaf(owner: &Owner) -> io::Result<(Value, Leaf)> {
    let body = json!({"version": 1, "name": owner.name, "root": owner.root, "kind": "project", "node": owner.project, "edges": owner.edges, "targets": owner.targets});
    let (digest, leaf) = fragment(&body)?;
    let reads = sha256_hex(&serde_json::to_vec(&json!([owner.edges, owner.node["dependencies"]]))?);
    let mut row = json!({"root": owner.root, "kind": "project", "fragment": digest, "bytes": leaf.bytes.len(), "edgesReads": reads, "targets": owner.targets});
    if let Some(config) = &owner.config { row["config"] = json!(config); }
    Ok((row, leaf))
}

/// 🏗️ Builds every document of the generation in parallel; the manifest says cold with generation 0 until `advance` places it.
pub fn build(sealing: &Sealing, threads: usize, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Built, Error> {
    checkpoint(cancelled)?;
    let rows = parallel::map(&sealing.owners, threads, cancelled, &|owner| owner_leaf(owner)).ok_or(Error::Cancelled)?;
    let mut leaves = Vec::with_capacity(rows.len() + 2);
    let mut owners = Map::new();
    for (owner, row) in sealing.owners.iter().zip(rows) {
        checkpoint(cancelled)?;
        let (row, leaf) = row?;
        owners.insert(owner.name.clone(), row);
        leaves.push(leaf);
    }
    checkpoint(cancelled)?;
    let (global, global_leaf) = fragment(&sealing.global)?;
    checkpoint(cancelled)?;
    let facts: Vec<(&str, &[(String, String)])> = sealing.owners.iter().map(|owner| (owner.name.as_str(), owner.facts.as_slice())).collect();
    let (fact_index, index_leaf) = leaf(INDEXES, "generation-index", ".facts.br", stored_brotli(&facts::encode(&facts)));
    leaves.extend([global_leaf, index_leaf]);
    let mut manifest = json!({
        "version": 1, "generation": 0, "parent": null, "identity": sealing.identity, "implementation": sealing.implementation, "env": sealing.env,
        "membership": sealing.membership, "frontier": null, "factIndex": fact_index, "global": global, "owners": owners,
        "built": {"kind": "cold", "base": null, "dirty": []}, "catalogueUnavailable": sealing.unavailable,
    });
    checkpoint(cancelled)?;
    if let Some(source) = &sealing.registry_source {
        let fragments: Vec<&str> = sealing.owners.iter().map(|owner| manifest["owners"][owner.name.as_str()]["fragment"].as_str().unwrap_or_default()).collect();
        let members: Vec<assembly::Member<'_>> = sealing.owners.iter().zip(&fragments).map(|(owner, fragment)| assembly::Member { name: &owner.name, fragment, project: &owner.project, edges: &owner.edges }).collect();
        let global_edges = sealing.global["edges"].as_array().cloned().unwrap_or_default();
        if let Some(assembled) = assembly::assemble(&members, &global_edges, &sealing.unavailable, &sealing.identity, source, serde_json::to_vec(&manifest).map_err(io::Error::from)?.len()) {
            manifest["assembly"] = assembled.receipt;
            leaves.push(assembled.leaf);
        }
    }
    checkpoint(cancelled)?;
    Ok(Built { leaves, manifest })
}


const TASK_OVERLAY_MAX_OWNERS: usize = 64;

/// 🧷️ The authenticated bytes of one privately assembled task cut.
pub struct TaskOverlay {
    pub manifest: Vec<u8>,
    pub manifest_digest: String,
    pub frames: Vec<u8>,
}

/// 🫧️ Assembles a bounded, already selected cut with no store or pointer writer.
pub fn task_overlay(sealing: &Sealing, authority: &Value, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<TaskOverlay, super::Error> {
    let unsupported = || io::Error::new(io::ErrorKind::InvalidInput, "unsupported private task overlay authority");
    if cancelled() { return Err(super::Error::Cancelled); }
    let source = sealing.registry_source.as_deref().ok_or_else(unsupported)?;
    if sealing.owners.is_empty() || sealing.owners.len() > TASK_OVERLAY_MAX_OWNERS
        || authority["owners"].as_array().is_none_or(|rows| rows.len() != sealing.owners.len() || rows.iter().zip(&sealing.owners).any(|(claimed, owner)| claimed != owner.name.as_str()))
        || authority["providers"].as_array().is_none_or(|rows| !rows.is_empty())
        || authority["externalInputs"].as_array().is_none_or(|rows| !rows.is_empty())
        || sealing.global["externalNodes"].as_object().is_none_or(|rows| !rows.is_empty())
        || !sealing.unavailable.is_empty() {
        return Err(unsupported().into());
    }
    let mut owners = Map::new();
    let mut members = Vec::new();
    for owner in &sealing.owners {
        if cancelled() { return Err(super::Error::Cancelled); }
        let (row, leaf) = owner_leaf(owner)?;
        if owners.insert(owner.name.clone(), row).is_some() { return Err(unsupported().into()); }
        members.push((owner, leaf.name));
    }
    let members: Vec<_> = members.iter().map(|(owner, leaf)| assembly::Member {
        name: &owner.name, fragment: leaf.strip_suffix(".json.br").unwrap_or(leaf), project: &owner.project, edges: &owner.edges,
    }).collect();
    let mut manifest = json!({"version":1,"taskOverlay":authority,"owners":owners});
    let edges = sealing.global["edges"].as_array().ok_or_else(unsupported)?;
    let assembled = assembly::assemble(&members, edges, &[], &sealing.identity, source, serde_json::to_vec(&manifest).map_err(io::Error::from)?.len()).ok_or_else(unsupported)?;
    if cancelled() { return Err(super::Error::Cancelled); }
    manifest["assembly"] = assembled.receipt;
    let (manifest_digest, manifest) = manifest_bytes(&manifest)?;
    Ok(TaskOverlay { manifest, manifest_digest, frames: assembled.leaf.bytes })
}

fn comparable(manifest: &Value) -> Value { json!([manifest["identity"], manifest["implementation"], manifest["env"], manifest["membership"], manifest["global"], manifest["owners"], manifest["catalogueUnavailable"], manifest["assembly"]]) }

/// 🔢️ Places the built manifest above the head: the unchanged head when nothing differs, otherwise the next generation with its delta provenance; a tombstone only raises the generation.
pub fn advance(manifest: &mut Value, head: Option<(&Value, &Value)>, tombstone: Option<&Value>) -> Option<(u64, String)> {
    if let Some((pointer, held)) = head {
        if comparable(held) == comparable(manifest) { return Some((pointer["generation"].as_u64().unwrap_or(0), pointer["manifest"].as_str().unwrap_or("").to_owned())); }
        manifest["generation"] = json!(pointer["generation"].as_u64().unwrap_or(0) + 1);
        manifest["parent"] = pointer["manifest"].clone();
        let mut dirty: BTreeSet<String> = manifest["owners"].as_object().into_iter().flatten().filter(|(name, row)| held["owners"][name.as_str()]["fragment"] != row["fragment"]).map(|(name, _)| name.clone()).collect();
        dirty.extend(held["owners"].as_object().into_iter().flatten().map(|(name, _)| name).filter(|name| manifest["owners"].get(name.as_str()).is_none()).cloned());
        manifest["built"] = json!({"kind": "delta", "base": pointer["generation"], "dirty": dirty});
    } else if let Some(tombstone) = tombstone {
        manifest["generation"] = json!(tombstone["generation"].as_u64().unwrap_or(0) + 1);
    }
    None
}

/// 📜️ The bytes and the digest of a manifest.
pub fn manifest_bytes(manifest: &Value) -> io::Result<(String, Vec<u8>)> {
    let bytes = serde_json::to_vec(manifest)?;
    Ok((sha256_hex(&bytes), bytes))
}

/// 📌️ The bytes of the pointer to a manifest.
pub fn pointer_bytes(manifest: &Value, digest: &str) -> io::Result<Vec<u8>> {
    Ok(serde_json::to_vec(&json!({"version": 1, "generation": manifest["generation"], "manifest": digest, "parent": manifest["parent"]}))?)
}

/// ♻️ The bytes of a tombstone pointer above the given head.
pub fn tombstone_bytes(pointer: Option<&Value>, reason: &str) -> io::Result<(u64, Vec<u8>)> {
    let generation = pointer.map_or(0, |held| held["generation"].as_u64().unwrap_or(0) + 1);
    Ok((generation, serde_json::to_vec(&json!({"version": 1, "generation": generation, "manifest": null, "parent": pointer.map_or(Value::Null, |held| held["manifest"].clone()), "reason": reason}))?))
}

/// 🧹️ The digests that a retained set of manifests keeps alive, per directory.
#[derive(Default)]
pub struct Live { pub manifests: BTreeSet<String>, pub fragments: BTreeSet<String>, pub indexes: BTreeSet<String>, pub assemblies: BTreeSet<String> }

/// 🧹️ Picks the newest `retain` manifests (and the head) and the documents they keep; `rows` are `(digest, manifest)` pairs.
pub fn live_of(rows: &[(String, Value)], head: Option<&str>) -> Live {
    let mut recent: Vec<&(String, Value)> = rows.iter().collect();
    recent.sort_by(|left, right| right.1["generation"].as_u64().cmp(&left.1["generation"].as_u64()));
    let mut live = Live::default();
    for (index, (digest, manifest)) in recent.into_iter().enumerate() {
        if index >= POLICY.retain_generations && head != Some(digest.as_str()) { continue; }
        live.manifests.insert(digest.clone());
        live.fragments.extend(manifest["owners"].as_object().into_iter().flatten().filter_map(|(_, row)| row["fragment"].as_str().map(str::to_owned)));
        live.fragments.extend(manifest["global"].as_str().map(str::to_owned));
        live.indexes.extend(manifest["factIndex"].as_str().map(str::to_owned));
        live.assemblies.extend(manifest["assembly"]["sha256"].as_str().map(str::to_owned));
    }
    live
}

/// 🧹️ Removes the documents no retained manifest keeps once they are older than the grace period; `remove` receives `(directory, file name)`.
pub fn retire(directory: &Path, head: Option<&str>, grace_milliseconds: u64, remove: &dyn Fn(&str, &str)) -> io::Result<()> {
    let mut rows = Vec::new();
    for entry in std::fs::read_dir(directory.join(MANIFESTS))?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(digest) = name.strip_suffix(".json").filter(|digest| digest.len() == 64) else { continue; };
        if let Ok(manifest) = serde_json::from_slice::<Value>(&std::fs::read(entry.path())?) { rows.push((digest.to_owned(), manifest)); }
    }
    let live = live_of(&rows, head);
    let cutoff = std::time::SystemTime::now() - std::time::Duration::from_millis(grace_milliseconds);
    for (sub, suffix, keep) in [(MANIFESTS, ".json", &live.manifests), (FRAGMENTS, ".json.br", &live.fragments), (FRAGMENTS, ".graph", &live.assemblies), (INDEXES, ".facts.br", &live.indexes)] {
        let Ok(entries) = std::fs::read_dir(directory.join(sub)) else { continue; };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(digest) = name.strip_suffix(suffix) else { continue; };
            if keep.contains(digest) || entry.metadata().and_then(|meta| meta.modified()).is_ok_and(|modified| modified >= cutoff) { continue; }
            remove(sub, &name);
        }
    }
    Ok(())
}

/// 🪞️ The files of the store, relative to its mount, that a reader of exactly this generation needs: the pointer, the manifest, the owner and global fragments, the fact index, the assembly and the input inventories it names.
pub fn serving_files(manifest: &Value, digest: &str) -> Vec<String> {
    let mut files = vec![format!("generations/{POINTER}"), format!("generations/{MANIFESTS}/{digest}.json")];
    files.extend(manifest["owners"].as_object().into_iter().flatten().filter_map(|(_, row)| row["fragment"].as_str()).chain(manifest["global"].as_str()).map(|fragment| format!("generations/{FRAGMENTS}/{fragment}.json.br")));
    files.extend(manifest["factIndex"].as_str().map(|index| format!("generations/{INDEXES}/{index}.facts.br")));
    files.extend(manifest["assembly"]["sha256"].as_str().map(|assembly| format!("generations/{FRAGMENTS}/{assembly}.graph")));
    files.extend(manifest["assembly"]["inventories"].as_array().into_iter().flatten().filter_map(|row| Some(format!("{}/{}.json", row["namespace"].as_str()?, row["digest"].as_str()?))));
    files.sort();
    files.dedup();
    files
}

/// 📖️ Reads the verified manifest the pointer selects.
pub fn read_current(directory: &Path) -> Option<(Value, Value)> {
    let pointer: Value = serde_json::from_slice(&std::fs::read(directory.join(POINTER)).ok()?).ok()?;
    let digest = pointer["manifest"].as_str()?;
    let bytes = std::fs::read(directory.join(MANIFESTS).join(format!("{digest}.json"))).ok()?;
    if sha256_hex(&bytes) != digest { return None; }
    Some((pointer, serde_json::from_slice(&bytes).ok()?))
}

/// 📖️ Reads the pointer document, which is also a tombstone once a reset left no manifest.
pub fn read_pointer(directory: &Path) -> Option<Value> { serde_json::from_slice(&std::fs::read(directory.join(POINTER)).ok()?).ok() }

/// ♻️ Replaces the head with a tombstone pointer; nothing is deleted, the retention sweep collects the documents later. Returns the tombstone generation.
pub fn invalidate(directory: &Path, reason: &str) -> io::Result<Option<u64>> {
    let Some(pointer) = read_pointer(directory) else { return Ok(None) };
    let (generation, bytes) = tombstone_bytes(Some(&pointer), reason)?;
    write_atomic(&directory.join(POINTER), &bytes)?;
    Ok(Some(generation))
}

/// 🔏️ Seals the generation into a plain directory, or reports the current one when nothing changed.
pub fn seal(directory: &Path, sealing: &Sealing, threads: usize, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Sealed, Error> {
    let mut built = build(sealing, threads, cancelled)?;
    let current = read_current(directory);
    let tombstone = if current.is_none() { read_pointer(directory) } else { None };
    checkpoint(cancelled)?;
    if let Some((generation, manifest)) = advance(&mut built.manifest, current.as_ref().map(|(pointer, held)| (pointer, held)), tombstone.as_ref()) {
        return Ok(Sealed { generation, manifest, unchanged: true, manifest_document: current.map(|(_, held)| held).unwrap_or(Value::Null) });
    }
    for leaf in &built.leaves {
        checkpoint(cancelled)?;
        let path = directory.join(leaf.directory).join(&leaf.name);
        if !path.exists() { write_atomic(&path, &leaf.bytes)?; }
    }
    let (digest, bytes) = manifest_bytes(&built.manifest)?;
    checkpoint(cancelled)?;
    write_atomic(&directory.join(MANIFESTS).join(format!("{digest}.json")), &bytes)?;
    write_pointer(directory, &pointer_bytes(&built.manifest, &digest)?, cancelled)?;
    retire(directory, Some(&digest), 0, &|sub, name| { let _ = std::fs::remove_file(directory.join(sub).join(name)); })?;
    Ok(Sealed { generation: built.manifest["generation"].as_u64().unwrap_or(0), manifest: digest, unchanged: false, manifest_document: built.manifest })
}
