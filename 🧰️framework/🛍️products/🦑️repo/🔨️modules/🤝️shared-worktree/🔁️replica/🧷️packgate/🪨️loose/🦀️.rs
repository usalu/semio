//! 🪨️ The drain of loose objects that a kept fleet pack already holds: the object id of a loose path, the token bucket that bounds the unlinks of any minute, the witness rule, the verdict on one path, the ids of a pack index and one drain step; the same rules as the TypeScript drain, checked against the shared vectors.
//! @see ./🟦️.ts
//! @see ../../🧪️tests/🧫️fixtures/🪨️loose-drain.json
//! @see ../🧬️schema/🔣️.json `LooseDrainPolicy`

use serde_json::Value;
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, sync::LazyLock, time::UNIX_EPOCH};

/// 🪨️ How a replica drains loose objects (schema `LooseDrainPolicy`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LooseDrainPolicy { pub rate_per_minute: u64, pub burst: u64, pub window_milliseconds: u64, pub window_bound: u64, pub step_milliseconds: u64, pub minimum_age_milliseconds: i64, pub witness_milliseconds: u64 }

static POLICY: LazyLock<LooseDrainPolicy> = LazyLock::new(|| {
    let schema = serde_json::from_str::<Value>(include_str!("../🧬️schema/🔣️.json")).expect("packgate schema");
    let held = &schema["definitions"]["LooseDrainPolicy"]["const"];
    let number = |name: &str| held[name].as_u64().unwrap_or_else(|| panic!("LooseDrainPolicy.{name}"));
    LooseDrainPolicy { rate_per_minute: number("ratePerMinute"), burst: number("burst"), window_milliseconds: number("windowMilliseconds"), window_bound: number("windowBound"), step_milliseconds: number("stepMilliseconds"), minimum_age_milliseconds: number("minimumAgeMilliseconds") as i64, witness_milliseconds: number("witnessMilliseconds") }
});

/// 🪨️ The declared drain policy.
pub fn loose_drain_policy() -> LooseDrainPolicy { *POLICY }

/// 🆔️ The object id of a loose object path of a SHA-1 repository (`.git/objects/<2 hex>/<38 hex>`); `None` for every other path, temporary names and SHA-256 objects included.
pub fn loose_object_id(path: &str) -> Option<String> {
    let rest = path.strip_prefix(".git/objects/")?;
    let (prefix, name) = rest.split_once('/')?;
    let hex = |text: &str, length: usize| text.len() == length && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    (hex(prefix, 2) && hex(name, 38)).then(|| format!("{prefix}{name}"))
}

/// 🪣️ The token bucket of the drain (schema `LooseDrainBudget`): credit in units of 1/windowMilliseconds of one unlink.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LooseDrainBudget { pub credit: u64, pub at: u64 }

impl LooseDrainBudget {
    /// 🪣️ A new bucket at `now`: empty, so a restarted daemon never bursts.
    pub fn new(now: u64) -> Self { Self { credit: 0, at: now } }
}

/// 🪣️ Takes up to `wanted` unlinks at `now`: the credit grows by `rate_per_minute` per elapsed millisecond (a clock that steps back adds nothing and keeps the later time) up to `burst` whole unlinks, then every whole unlink taken costs `window_milliseconds` of credit.
pub fn take_loose_drain(budget: LooseDrainBudget, now: u64, wanted: u64, policy: &LooseDrainPolicy) -> (u64, LooseDrainBudget) {
    let credit = (budget.credit + now.saturating_sub(budget.at) * policy.rate_per_minute).min(policy.burst * policy.window_milliseconds);
    let taken = wanted.min(credit / policy.window_milliseconds);
    (taken, LooseDrainBudget { credit: credit - taken * policy.window_milliseconds, at: budget.at.max(now) })
}

/// 🧾️ What a machine knows of one pack stem (schema `LooseWitnessFacts`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LooseWitnessFacts { pub pack_put: bool, pub idx_put: bool, pub keep_put: bool, pub pack_live: bool, pub idx_live: bool, pub pack_complete: bool, pub retire_authorised: bool }

/// 🧾️ Whether a pack may witness loose objects: a kept fleet pack applied here with the size of the register that this machine's consolidator has not authorised to retire.
pub fn loose_witness(facts: &LooseWitnessFacts) -> bool { facts.pack_put && facts.idx_put && facts.keep_put && facts.pack_live && facts.idx_live && facts.pack_complete && !facts.retire_authorised }

/// 🧾️ What a machine knows of one pack stem that only it holds (schema `LocalWitnessFacts`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LocalWitnessFacts { pub pack_on_disk: bool, pub idx_on_disk: bool, pub keep_on_disk: bool, pub fleet_holds: bool, pub retire_authorised: bool }

/// 🧾️ Whether a pack that only this machine holds may absorb queued loose objects (never drain them): `.pack`, `.idx` and `.keep` on disk, no live entry of the stem in the fleet register, not authorised to retire.
pub fn local_witness(facts: &LocalWitnessFacts) -> bool { facts.pack_on_disk && facts.idx_on_disk && facts.keep_on_disk && !facts.fleet_holds && !facts.retire_authorised }

/// ⚖️ The verdict on one path (schema `LooseVerdict`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LooseVerdict { NotObject, Queued, Unwitnessed, Young, Drain }

impl LooseVerdict {
    /// 🏷️ The schema name of the verdict.
    pub fn name(self) -> &'static str { match self { Self::NotObject => "not-object", Self::Queued => "queued", Self::Unwitnessed => "unwitnessed", Self::Young => "young", Self::Drain => "drain" } }
}

/// ⚖️ The verdict on one path below `.git/objects`, in the order of the schema: not-object, queued, unwitnessed, young, drain.
pub fn loose_verdict(path: &str, witnessed: bool, age_milliseconds: i64, queued: bool, policy: &LooseDrainPolicy) -> LooseVerdict {
    if loose_object_id(path).is_none() { return LooseVerdict::NotObject; }
    if queued { return LooseVerdict::Queued; }
    if !witnessed { return LooseVerdict::Unwitnessed; }
    if age_milliseconds < policy.minimum_age_milliseconds { LooseVerdict::Young } else { LooseVerdict::Drain }
}

/// 🛡️ The verdict on one file before the publish walk puts it (schema `LoosePublishVerdict`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoosePublish { NotObject, Held, Publish }

impl LoosePublish {
    /// 🏷️ The schema name of the verdict.
    pub fn name(self) -> &'static str { match self { Self::NotObject => "not-object", Self::Held => "held", Self::Publish => "publish" } }
}

/// 🛡️ Whether a loose object file is published: never when a kept pack of this machine contains it (`held`), because the pack carries it and a loose copy of it is the echo of a restart or a repack; a new object (no pack contains it) goes out; every other path is not an object and the walk decides as for any file.
pub fn loose_publish_verdict(path: &str, held: bool) -> LoosePublish {
    if loose_object_id(path).is_none() { LoosePublish::NotObject } else if held { LoosePublish::Held } else { LoosePublish::Publish }
}

/// 🗂️ The sorted object ids of one pack index (version 2, SHA-1) with its fan-out table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackNames { fanout: Vec<u32>, names: Vec<u8> }

impl PackNames {
    /// 📖️ Reads the ids of the index file `idx`; `None` when it is no complete version 2 index.
    pub fn read(idx: &Path) -> Option<Self> {
        let bytes = fs::read(idx).ok()?;
        if bytes.len() < 8 + 1024 + 40 || bytes[..4] != [0xff, b't', b'O', b'c'] || bytes[4..8] != [0, 0, 0, 2] { return None; }
        let fanout: Vec<u32> = (0..256).map(|index| u32::from_be_bytes(bytes[8 + 4 * index..12 + 4 * index].try_into().unwrap_or_default())).collect();
        let count = *fanout.last()? as usize;
        if bytes.len() < 8 + 1024 + count * 28 + 40 { return None; }
        Some(Self { names: bytes[1032..1032 + count * 20].to_vec(), fanout })
    }

    /// 🔢️ How many ids the index holds.
    pub fn count(&self) -> usize { self.names.len() / 20 }

    /// 🔎️ Whether the index holds the 20-byte id `name`.
    pub fn holds(&self, name: &[u8; 20]) -> bool {
        let first = usize::from(name[0]);
        let (mut low, mut high) = (if first == 0 { 0 } else { self.fanout[first - 1] as usize }, self.fanout[first] as usize);
        while low < high {
            let middle = (low + high) / 2;
            match self.names[middle * 20..middle * 20 + 20].cmp(name.as_slice()) { std::cmp::Ordering::Equal => return true, std::cmp::Ordering::Less => low = middle + 1, std::cmp::Ordering::Greater => high = middle }
        }
        false
    }
}

fn decode(oid: &str) -> Option<[u8; 20]> {
    if oid.len() != 40 { return None; }
    let mut name = [0u8; 20];
    for (index, slot) in name.iter_mut().enumerate() { *slot = u8::from_str_radix(oid.get(index * 2..index * 2 + 2)?, 16).ok()?; }
    Some(name)
}

/// 🔎️ The ids the witness packs of a machine hold, with the index tables kept across loads while an index file is unchanged.
#[derive(Debug, Default)]
pub struct LooseWitness { pub stems: Vec<String>, tables: BTreeMap<PathBuf, (String, PackNames)> }

fn stamp(meta: &fs::Metadata) -> String {
    let modified = meta.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0, |span| span.as_nanos());
    #[cfg(unix)]
    { use std::os::unix::fs::MetadataExt; format!("{}:{}:{}:{modified}", meta.dev(), meta.ino(), meta.len()) }
    #[cfg(not(unix))]
    { format!("{}:{modified}", meta.len()) }
}

impl LooseWitness {
    /// 🔎️ Loads the witness of `stems` from their index files below `.git/objects/pack`: a table is read again only when its index changed, tables of other stems are dropped, an unreadable index witnesses nothing.
    pub fn load(&mut self, worktree: &Path, stems: &[String]) {
        let directory = worktree.join(".git").join("objects").join("pack");
        let mut tables = BTreeMap::new();
        let mut kept = Vec::new();
        for stem in stems {
            let file = directory.join(format!("{stem}.idx"));
            let Ok(meta) = fs::metadata(&file) else { continue };
            let seal = stamp(&meta);
            let table = match self.tables.remove(&file) { Some((held, table)) if held == seal => Some(table), _ => PackNames::read(&file) };
            if let Some(table) = table { tables.insert(file, (seal, table)); kept.push(stem.clone()); }
        }
        self.tables = tables;
        self.stems = kept;
    }

    /// 🔢️ How many ids the witness packs hold together.
    pub fn objects(&self) -> usize { self.tables.values().map(|(_, table)| table.count()).sum() }

    /// 🔎️ Whether a witness pack holds the hexadecimal id `oid` (SHA-1 only).
    pub fn holds(&self, oid: &str) -> bool { decode(oid).is_some_and(|name| self.tables.values().any(|(_, table)| table.holds(&name))) }
}

/// 📊️ What one drain step did (schema `LooseDrain`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LooseDrain { pub examined: u64, pub drained: u64, pub directories: u64, pub cursor: u8 }

fn age_of(meta: &fs::Metadata, now: u64) -> i64 {
    let millis = |time: std::io::Result<std::time::SystemTime>| time.ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map_or(0, |span| span.as_millis() as i64);
    #[cfg(unix)]
    let changed = { use std::os::unix::fs::MetadataExt; meta.ctime() * 1000 + meta.ctime_nsec() / 1_000_000 };
    #[cfg(not(unix))]
    let changed = 0;
    now as i64 - millis(meta.modified()).max(changed)
}

/// 🪨️ One drain step: reads the fan-out directories of `.git/objects` from `cursor` on (at most all 256 once) and unlinks every loose object whose verdict is `drain` until `take` unlinks are done (a file it cannot unlink stays and is not counted); the next step starts in the directory this one stopped in. Nothing is published.
pub fn drain_loose_objects(worktree: &Path, witness: &LooseWitness, take: u64, cursor: u8, now: u64, queued: &dyn Fn(&str) -> bool, drained: &mut dyn FnMut(&str), policy: &LooseDrainPolicy) -> LooseDrain {
    let mut step = LooseDrain { cursor, ..LooseDrain::default() };
    while step.drained < take && step.directories < 256 {
        let prefix = format!("{:02x}", step.cursor);
        let directory = worktree.join(".git").join("objects").join(&prefix);
        let mut names: Vec<String> = fs::read_dir(&directory).map(|entries| entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok()).collect()).unwrap_or_default();
        names.sort();
        step.directories += 1;
        let mut full = false;
        for name in names {
            let path = format!(".git/objects/{prefix}/{name}");
            let Some(oid) = loose_object_id(&path) else { continue };
            step.examined += 1;
            let (witnessed, waiting) = (witness.holds(&oid), queued(&path));
            if waiting || !witnessed { continue; }
            let file = directory.join(&name);
            let Ok(meta) = fs::symlink_metadata(&file) else { continue };
            if !meta.is_file() || loose_verdict(&path, witnessed, age_of(&meta, now), waiting, policy) != LooseVerdict::Drain { continue; }
            if step.drained >= take { full = true; break; }
            if fs::remove_file(&file).is_ok() { step.drained += 1; drained(&path); }
        }
        if full || step.drained >= take { break; }
        step.cursor = step.cursor.wrapping_add(1);
    }
    step
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
