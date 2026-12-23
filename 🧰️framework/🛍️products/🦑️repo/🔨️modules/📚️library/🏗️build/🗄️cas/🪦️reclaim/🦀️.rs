//! 🪦️ Removes named objects from the host content-addressed store when nobody needs them any more. An owner that knows its entries no longer reference a blob offers the digest here; the store applies its own protections (a live pin, a live entry of a registered holder, a lease as the input of a live action, an access within the minimum age, a hard link into a workspace) just before every removal, so the shared store stays correct for its other users.
//! The same module reads what protects an object, so the remote cache and the native build can call it instead of keeping a copy.
//! @see ../🧬️schema/🔣️.json
//! @see https://doc.rust-lang.org/std/fs/fn.hard_link.html

use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("cas schema"));
fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }
fn number(name: &str) -> u64 { policy()[name].as_u64().expect("cas policy number") }

/// 🔤️ Whether text is a lowercase hexadecimal sha256 digest.
pub fn is_digest(text: &str) -> bool { text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

/// 🗄️ A host store: its root and the object fan-out of its policy.
#[derive(Debug, Clone)]
pub struct Store { pub root: PathBuf, pub fan_out: usize }

impl Store {
    /// 🗄️ The store at `root` with the authored policy.
    pub fn new(root: &Path) -> Store { Store { root: root.to_owned(), fan_out: number("fanOutHexLength") as usize } }
    /// 🏠️ The host store root: `SEMIO_CAS_ROOT`, else `%LOCALAPPDATA%\semio\cas` on Windows and `~/.cache/semio/cas` elsewhere; one root serves every workspace of the user.
    pub fn host_root(environment: &dyn Fn(&str) -> Option<String>, windows: bool, home: &Path) -> PathBuf {
        if let Some(explicit) = environment("SEMIO_CAS_ROOT").filter(|root| !root.is_empty()) { return PathBuf::from(explicit); }
        if windows { return environment("LOCALAPPDATA").map_or_else(|| home.join("AppData").join("Local"), PathBuf::from).join("semio").join("cas"); }
        home.join(".cache").join("semio").join("cas")
    }
    /// 🏠️ The host store of this account and process environment.
    pub fn host() -> Store {
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_default();
        Store::new(&Store::host_root(&|name| std::env::var(name).ok(), cfg!(windows), &home))
    }
    /// 📍️ Where the object of a digest lives.
    pub fn object_path(&self, hash: &str) -> PathBuf { self.root.join("v1").join("o").join(&hash[..self.fan_out]).join(&hash[self.fan_out..]) }
    /// 🗜️ The files that hold the object of a digest, the raw one before the packed one (`🗜️packed`).
    pub fn forms(&self, hash: &str) -> Vec<(PathBuf, std::fs::Metadata)> {
        let raw = self.object_path(hash);
        let packed = PathBuf::from(format!("{}{PACKED_SUFFIX}", raw.display()));
        [raw, packed].into_iter().filter_map(|path| std::fs::symlink_metadata(&path).ok().map(|meta| (path, meta))).collect()
    }
}

fn modified_ms(path: &Path) -> Option<u64> { Some(std::fs::symlink_metadata(path).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as u64) }

fn alive(pid: u64, start_ms: u64) -> bool {
    if start_ms == 0 { return true; }
    match semio_framework_process_identity::process_start(pid) {
        Some(started) => started.abs_diff(start_ms) <= 3000,
        None => !semio_framework_process_identity::process_is_absent(pid),
    }
}

fn names(directory: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(directory).into_iter().flatten().flatten().filter_map(|entry| entry.file_name().into_string().ok()).collect();
    found.sort();
    found
}

/// 📌️ The digests pinned at `now_ms` by a live holder with an unexpired lease, with the holder of the first pin; expired or orphaned pin files are removed.
pub fn read_pins(root: &Path, now_ms: u64) -> HashMap<String, String> {
    let directory = root.join("v1").join("p");
    let mut pinned = HashMap::new();
    for name in names(&directory) {
        if !name.ends_with(".json") || name.starts_with('.') { continue; }
        let file = directory.join(&name);
        let Some(pin) = std::fs::read(&file).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()) else { continue };
        let holder = pin["pid"].as_u64().zip(pin["startMs"].as_u64()).is_some_and(|(pid, start)| alive(pid, start));
        if pin["expiresAtMs"].as_u64().is_none_or(|expires| expires <= now_ms) || !holder { let _ = std::fs::remove_file(&file); continue; }
        for digest in pin["digests"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|digest| is_digest(digest)) {
            pinned.entry(digest.to_owned()).or_insert_with(|| pin["holder"].as_str().unwrap_or("").to_owned());
        }
    }
    pinned
}

/// ⏳️ The expiry one lease line grants: the scheduler's operation lease (`op-<action>`) as written; a requester's lease at most `requester_lease_ms` after it was taken, and never past the operation lease of the same action once the scheduler holds that operation.
pub fn lease_until(action: &str, row: (u64, u64), actions: &BTreeMap<String, (u64, u64)>, requester_lease_ms: u64) -> u64 {
    if action.starts_with("op-") { return row.1; }
    let bounded = row.1.min(row.0.saturating_add(requester_lease_ms));
    match (action.is_empty(), actions.get(&format!("op-{action}"))) { (false, Some(operation)) if operation.0 >= row.0 => bounded.min(operation.1), _ => bounded }
}

/// ⏳️ The leases of the transient inputs: per digest the latest expiry over the actions holding it (per action the latest line by its time, a release being such a line with its short grace). Unreadable lines are skipped.
pub fn read_leases(root: &Path) -> HashMap<String, u64> {
    let directory = root.join("v1").join("x");
    let mut rows: HashMap<String, BTreeMap<String, (u64, u64)>> = HashMap::new();
    for name in names(&directory).into_iter().filter(|name| name.ends_with(".jsonl")) {
        let Ok(bytes) = std::fs::read(directory.join(&name)) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        let complete = text.rfind('\n').map_or("", |end| &text[..end]);
        for line in complete.split('\n').filter(|line| !line.is_empty()) {
            let Ok(row) = serde_json::from_str::<Value>(line) else { continue };
            let (Some(digest), Some(until)) = (row["d"].as_str().filter(|digest| is_digest(digest)), row["u"].as_u64()) else { continue };
            let at = row["a"].as_u64().unwrap_or(0);
            let action = row["h"].as_str().unwrap_or("").to_owned();
            let actions = rows.entry(digest.to_owned()).or_default();
            match actions.get_mut(&action) { None => { actions.insert(action, (at, until)); } Some(held) if at > held.0 => *held = (at, until), Some(held) if at == held.0 => held.1 = held.1.max(until), Some(_) => {} }
        }
    }
    let requester = number("requesterLeaseMs");
    rows.into_iter().map(|(digest, actions)| { let until = actions.iter().map(|(action, row)| lease_until(action, *row, &actions, requester)).max().unwrap_or(0); (digest, until) }).filter(|(_, until)| *until > 0).collect()
}

/// 🫂️ The digests the live entries of the registered holders keep alive, with the first holder naming each; a record that expired or whose root vanished is removed.
pub fn read_held(root: &Path, now_ms: u64) -> HashMap<String, String> {
    let directory = root.join("v1").join("h");
    let mut held = HashMap::new();
    for name in names(&directory) {
        if !name.ends_with(".json") || name.starts_with('.') { continue; }
        let file = directory.join(&name);
        let Some(row) = std::fs::read(&file).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()) else { continue };
        let (Some(holder), Some(root_path), Some(expires)) = (row["holder"].as_str(), row["root"].as_str(), row["expiresAtMs"].as_u64()) else { continue };
        if row["version"] != 1 || format!("{holder}.json") != name { continue; }
        if expires <= now_ms || !Path::new(root_path).exists() { let _ = std::fs::remove_file(&file); continue; }
        for index in row["indexes"].as_array().into_iter().flatten() {
            let paths: Vec<Vec<&str>> = index["references"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|path| path.split('.').collect()).collect();
            for entry in json_files(Path::new(index["directory"].as_str().unwrap_or(""))) {
                let Some(value) = std::fs::read(&entry).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()) else { continue };
                let mut found = HashSet::new();
                for path in &paths { pick(&value, path, &mut found); }
                for digest in found { held.entry(digest).or_insert_with(|| holder.to_owned()); }
            }
        }
    }
    held
}

fn pick(value: &Value, path: &[&str], found: &mut HashSet<String>) {
    let Some((head, rest)) = path.split_first() else { if let Some(text) = value.as_str().filter(|text| is_digest(text)) { found.insert(text.to_owned()); } return; };
    match value {
        Value::Array(items) if *head == "*" => items.iter().for_each(|item| pick(item, rest, found)),
        Value::Object(map) if *head == "*" => map.values().for_each(|item| pick(item, rest, found)),
        Value::Object(map) => { if let Some(item) = map.get(*head) { pick(item, rest, found); } }
        _ => {}
    }
}

fn json_files(directory: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for name in names(directory) {
        if name.starts_with('.') { continue; }
        let path = directory.join(&name);
        let Ok(kind) = std::fs::symlink_metadata(&path).map(|meta| meta.file_type()) else { continue };
        if kind.is_dir() { files.extend(json_files(&path)); } else if kind.is_file() && name.ends_with(".json") { files.push(path); }
    }
    files
}

fn keeper_path(store: &Store, holder: &str, hash: &str) -> PathBuf { store.root.join("v1").join("k").join(holder).join(&hash[..store.fan_out]).join(&hash[store.fan_out..]) }

/// 🔗️ How many of the hard links of an object belong to holders (keeper links).
pub fn keeper_count(store: &Store, hash: &str) -> u64 {
    names(&store.root.join("v1").join("k")).iter().filter(|holder| std::fs::symlink_metadata(keeper_path(store, holder, hash)).is_ok_and(|meta| meta.is_file())).count() as u64
}

/// 🔗️ Releases every keeper link of one object; returns the links removed.
pub fn drop_keepers(store: &Store, hash: &str) -> u64 {
    names(&store.root.join("v1").join("k")).iter().filter(|holder| std::fs::remove_file(keeper_path(store, holder, hash)).is_ok()).count() as u64
}

/// 📒️ The latest access time of every digest of one shard of the access ledger (the newest line over every segment).
pub fn read_shard(root: &Path, shard: &str) -> HashMap<String, u64> {
    let directory = root.join("v1").join("l").join(shard);
    let mut latest = HashMap::new();
    for name in names(&directory).into_iter().filter(|name| name.ends_with(".jsonl") && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))) {
        let Ok(bytes) = std::fs::read(directory.join(&name)) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        let complete = text.rfind('\n').map_or("", |end| &text[..end]);
        for line in complete.split('\n') {
            let Ok(event) = serde_json::from_str::<Value>(line) else { continue };
            let (Some(digest), Some(at)) = (event["d"].as_str().filter(|digest| is_digest(digest)), event["t"].as_u64()) else { continue };
            let slot = latest.entry(digest.to_owned()).or_insert(0u64);
            *slot = (*slot).max(at);
        }
    }
    latest
}

/// 🔬️ What is known about one object when it is judged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facts { pub exists: bool, pub is_file: bool, pub links: u64, pub keepers: u64, pub held: bool, pub pinned: bool, pub leased: bool, pub age_ms: u64 }

/// ⚖️ Why an object stays or goes: the first protection that applies, in the order the store applies them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict { Missing, Shared, Pinned, Held, Leased, Recent, Reclaim }

/// ⚖️ Judges one object. Pure: an object that is not a file is missing; an object with foreign hard links (beyond its keepers) is shared unless a live entry holds it; then a pin, a live entry, a lease and the minimum age protect it.
pub fn judge(facts: &Facts, minimum_age_ms: u64) -> Verdict {
    if !facts.exists || !facts.is_file { return Verdict::Missing; }
    if !facts.held && facts.links > 1 && facts.links - facts.keepers > 1 { return Verdict::Shared; }
    if facts.pinned { return Verdict::Pinned; }
    if facts.held { return Verdict::Held; }
    if facts.leased { return Verdict::Leased; }
    if facts.age_ms < minimum_age_ms { return Verdict::Recent; }
    Verdict::Reclaim
}

/// 🔭️ One directory read that is repeated only when the directory changed: the names, sizes, inodes and modification times of its entries are the stamp, taken before every read so a change during a read only costs one more read. A reclaim that judges thousands of objects against a lease log of gigabytes re-reads it per removal otherwise and never finishes; this keeps the re-read right before every removal and makes it free while nothing was written.
pub struct Watched<'a, T> { directory: PathBuf, read: Box<dyn Fn() -> T + 'a>, stamp: Vec<(String, u64, u64, u128)>, value: T, pub reads: u64 }

impl<'a, T> Watched<'a, T> {
    /// 🔭️ Reads `directory` through `read` once.
    pub fn new(directory: PathBuf, read: impl Fn() -> T + 'a) -> Self {
        let stamp = stamp_of(&directory);
        let value = read();
        Watched { directory, read: Box::new(read), stamp, value, reads: 1 }
    }
    /// 🔭️ The last value, without looking at the directory.
    pub fn value(&self) -> &T { &self.value }
    /// 🔭️ The value of the directory as it is now: read again only when its stamp changed.
    pub fn fresh(&mut self) -> &T {
        let current = stamp_of(&self.directory);
        if current != self.stamp {
            self.stamp = current;
            self.value = (self.read)();
            self.reads += 1;
        }
        &self.value
    }
}

fn stamp_of(directory: &Path) -> Vec<(String, u64, u64, u128)> {
    names(directory).into_iter().filter_map(|name| {
        let meta = std::fs::symlink_metadata(directory.join(&name)).ok()?;
        Some((name, meta.len(), meta.ino(), meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos()))
    }).collect()
}

/// 🪦️ What a reclaim did: objects removed with their bytes, and why the others stayed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Reclaim { pub entries: u64, pub bytes: u64, pub pinned: u64, pub held: u64, pub recent: u64, pub shared: u64, pub leased: u64, pub missing: u64 }

/// 🗜️ The suffix of a packed object, one with `🗜️packed/🧬️schema/🔣️.json`.
const PACKED_SUFFIX: &str = ".z";

/// 🪦️ How a reclaim is run: the clock, a dry run that only counts and the cancellation probe.
pub struct Options<'a> { pub now_ms: u64, pub dry_run: bool, pub cancelled: &'a dyn Fn() -> bool }

/// 🪦️ Removes the named objects from the host store when nobody needs them any more. Pins and leases are read again right before every removal. Stops at a cancellation with what was done.
pub fn reclaim(store: &Store, hashes: &[String], options: &Options<'_>) -> Reclaim {
    let minimum = number("minAgeMs");
    let mut result = Reclaim::default();
    let mut pins = Watched::new(store.root.join("v1").join("p"), || read_pins(&store.root, options.now_ms));
    let mut leases = Watched::new(store.root.join("v1").join("x"), || read_leases(&store.root));
    let held = read_held(&store.root, options.now_ms);
    let mut views: HashMap<String, HashMap<String, u64>> = HashMap::new();
    let mut seen = HashSet::new();
    let mut checked = 0u64;
    for hash in hashes {
        if !is_digest(hash) || !seen.insert(hash.as_str()) { continue; }
        if (options.cancelled)() { break; }
        let forms = store.forms(hash);
        let meta = forms.first().map(|(_, meta)| meta.clone());
        let probe = |pins: &HashMap<String, String>, leases: &HashMap<String, u64>, age_ms: u64, links: u64, keepers: u64| Facts { exists: meta.is_some(), is_file: meta.as_ref().is_some_and(|meta| meta.is_file()), links, keepers, held: held.contains_key(hash), pinned: pins.contains_key(hash), leased: leases.get(hash).is_some_and(|until| *until > options.now_ms), age_ms };
        let links = forms.iter().map(|(_, meta)| MetadataExt::nlink(meta)).max().unwrap_or(0);
        let keepers = if links > 1 && !held.contains_key(hash) { keeper_count(store, hash) } else { 0 };
        checked += 1;
        if checked % 64 == 0 { pins.fresh(); }
        let shard = hash[..store.fan_out].to_owned();
        let view = views.entry(shard.clone()).or_insert_with(|| read_shard(&store.root, &shard));
        let stamp = forms.iter().filter_map(|(path, _)| modified_ms(path)).max().unwrap_or(0).max(view.get(hash).copied().unwrap_or(0));
        let verdict = judge(&probe(pins.value(), leases.value(), options.now_ms.saturating_sub(stamp), links, keepers), minimum);
        match verdict {
            Verdict::Missing => result.missing += 1,
            Verdict::Shared => result.shared += 1,
            Verdict::Pinned => result.pinned += 1,
            Verdict::Held => result.held += 1,
            Verdict::Leased => result.leased += 1,
            Verdict::Recent => result.recent += 1,
            Verdict::Reclaim => {
                let size = forms.iter().map(|(_, meta)| meta.len()).sum::<u64>();
                if !options.dry_run {
                    if pins.fresh().contains_key(hash) { result.pinned += 1; continue; }
                    if leases.fresh().get(hash).is_some_and(|until| *until > options.now_ms) { result.leased += 1; continue; }
                    drop_keepers(store, hash);
                    if forms.iter().filter(|(path, _)| std::fs::remove_file(path).is_ok()).count() == 0 { result.missing += 1; continue; }
                }
                result.entries += 1;
                result.bytes += size;
            }
        }
    }
    result
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
