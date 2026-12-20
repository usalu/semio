//! 🌾️ Raising the declared capacity of a directory partition without moving a byte of content: the decision, the crash-safe replacement of anchor and receipt, the recovery of an interrupted growth and the pass over the partitions.
//! @see ./🟦️.ts

use semio_framework_io_ordered_json::Json;
use semio_framework_native_image_grow::{at, Control, ImageLease, Leased, Row};
use semio_framework_repo_cache_elastic::host_share_capacity;
use std::{path::{Path, PathBuf}, sync::LazyLock};

static SCHEMA: LazyLock<Json> = LazyLock::new(|| Json::parse(include_str!("../🧬️schema/🔣️.json")).expect("authored directory schema"));
const MIB: u64 = 1048576;
const MINIMUM: u64 = 33554432;
const MAXIMUM: u64 = 1099511627776;

fn growth(key: &str) -> &'static Json { at(&SCHEMA, &["definitions", "Growth", "const", key]) }
fn protocol(key: &str) -> &'static Json { at(&SCHEMA, &["definitions", "Protocol", "const", key]) }
fn name(value: &Json) -> &str { value.as_str().unwrap_or("") }
fn refuse(key: &str) -> String { format!("{} / {}", name(at(growth("refusals"), &[key, "en"])), name(at(growth("refusals"), &[key, "de"]))) }
fn total() -> u64 { growth("progressSteps").as_f64().unwrap_or(4.0) as u64 }
fn unit() -> u64 { growth("unitBytes").as_f64().unwrap_or(MIB as f64) as u64 }

/// 🧵️ What recovery of an interrupted growth did: nothing, the staging files were removed (the old capacity stands) or the receipt of a committed anchor was written (the new capacity stands).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recovery { Clean, RolledBack, Completed }

/// 🪪️ The identity of a partition directory: device and inode as decimal text and the mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity { pub dev: String, pub ino: String, pub mode: u64 }

/// ⚓️ The immutable partition anchor: its envelope, its empty placeholder and the declared case folding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Anchor { pub filesystem_bytes: u64, pub maximum_physical_bytes: u64, pub underlying: Identity, pub case_fold: bool }

fn digits(text: &str, first_nonzero: bool) -> bool { (1..=20).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_digit()) && !(first_nonzero && text.starts_with('0')) }

/// 📜️ Serializes the anchor canonically; refuses an anchor outside its closed schema.
pub fn anchor_bytes(anchor: &Anchor) -> Result<Vec<u8>, String> {
    let range = MINIMUM..=MAXIMUM;
    if !range.contains(&anchor.filesystem_bytes) || !range.contains(&anchor.maximum_physical_bytes) || !digits(&anchor.underlying.dev, false) || !digits(&anchor.underlying.ino, true) || anchor.underlying.mode > 65535 { return Err("Closed directory anchor required".into()); }
    let fold = if anchor.case_fold { r#","caseFold":"insensitive""# } else { "" };
    Ok(format!(r#"{{"version":1,"kind":"{}","filesystemBytes":{},"maximumPhysicalBytes":{},"underlying":{{"dev":"{}","ino":"{}","mode":{}}}{fold}}}"#, name(protocol("kind")), anchor.filesystem_bytes, anchor.maximum_physical_bytes, anchor.underlying.dev, anchor.underlying.ino, anchor.underlying.mode).into_bytes().into_iter().chain(*b"\n").collect())
}

/// 📖️ Admits only canonical bounded anchor bytes.
pub fn read_anchor(bytes: &[u8]) -> Result<Anchor, String> {
    let bounded = bytes.len() as f64 <= protocol("maximumAnchorBytes").as_f64().unwrap_or(0.0);
    let text = std::str::from_utf8(bytes).map_err(|_| "Bounded directory anchor required".to_owned())?;
    let row = Json::parse(text).filter(|_| bounded).ok_or("Bounded directory anchor required")?;
    let number = |key: &str| row.get(key).and_then(Json::as_f64).filter(|value| value.fract() == 0.0 && *value >= 0.0).map(|value| value as u64);
    let who = row.get("underlying").ok_or("Canonical directory anchor required")?;
    let identity = Identity { dev: who.get("dev").and_then(Json::as_str).unwrap_or("").to_owned(), ino: who.get("ino").and_then(Json::as_str).unwrap_or("").to_owned(), mode: who.get("mode").and_then(Json::as_f64).unwrap_or(-1.0) as u64 };
    let anchor = Anchor { filesystem_bytes: number("filesystemBytes").unwrap_or(0), maximum_physical_bytes: number("maximumPhysicalBytes").unwrap_or(0), underlying: identity, case_fold: row.get("caseFold").is_some() };
    if anchor_bytes(&anchor).is_ok_and(|canonical| canonical == bytes) { Ok(anchor) } else { Err("Canonical directory anchor required".into()) }
}

/// 🪢️ The only effects a growth has, as one replaceable seam so a test can fail any of them.
pub trait Files: Sync {
    fn create(&self, path: &Path, bytes: &[u8]) -> Result<(), String>;
    fn stat(&self, path: &Path) -> Result<Option<(u64, u64, u64)>, String>;
    fn read(&self, path: &Path) -> Result<Option<Vec<u8>>, String>;
    fn rename(&self, from: &Path, to: &Path) -> Result<(), String>;
    fn remove(&self, path: &Path) -> Result<(), String>;
    fn flush(&self, directory: &Path) -> Result<(), String>;
    fn identity(&self, directory: &Path) -> Result<Identity, String>;
}

/// 🧶️ The effects over the real filesystem: exclusive durable create without following links, a single plain-file observation, bounded reads, atomic replacing rename and the durable directory flush.
pub struct SystemFiles;

fn missing(error: &std::io::Error) -> bool { error.kind() == std::io::ErrorKind::NotFound }

#[cfg(unix)]
fn physical(facts: &std::fs::Metadata) -> (u64, u64, u32) { use std::os::unix::fs::MetadataExt; (facts.dev(), facts.ino(), facts.mode()) }
#[cfg(not(unix))]
fn physical(_: &std::fs::Metadata) -> (u64, u64, u32) { (0, 0, 0) }

impl Files for SystemFiles {
    fn create(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        use std::io::Write;
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
        let mut file = options.open(path).map_err(|error| error.to_string())?;
        file.write_all(bytes).and_then(|_| file.sync_all()).map_err(|error| error.to_string())
    }
    fn stat(&self, path: &Path) -> Result<Option<(u64, u64, u64)>, String> {
        match std::fs::symlink_metadata(path) {
            Ok(facts) => {
                let single = { #[cfg(unix)] { std::os::unix::fs::MetadataExt::nlink(&facts) == 1 } #[cfg(not(unix))] { true } };
                if !facts.is_file() || !single { return Err(format!("Single plain file required: {}", path.display())); }
                let (dev, ino, _) = physical(&facts);
                Ok(Some((dev, ino, facts.len())))
            }
            Err(error) if missing(&error) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }
    fn read(&self, path: &Path) -> Result<Option<Vec<u8>>, String> {
        match std::fs::symlink_metadata(path) {
            Ok(facts) if facts.file_type().is_symlink() => Err("Plain file required".into()),
            Ok(_) => std::fs::read(path).map(Some).map_err(|error| error.to_string()),
            Err(error) if missing(&error) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }
    fn rename(&self, from: &Path, to: &Path) -> Result<(), String> { std::fs::rename(from, to).map_err(|error| error.to_string()) }
    fn remove(&self, path: &Path) -> Result<(), String> { match std::fs::remove_file(path) { Err(error) if !missing(&error) => Err(error.to_string()), _ => Ok(()) } }
    fn flush(&self, directory: &Path) -> Result<(), String> { if cfg!(unix) { std::fs::File::open(directory).and_then(|file| file.sync_all()).map_err(|error| error.to_string()) } else { Ok(()) } }
    fn identity(&self, directory: &Path) -> Result<Identity, String> {
        let facts = std::fs::symlink_metadata(directory).map_err(|error| error.to_string())?;
        if !facts.is_dir() { return Err("Actual directory required".into()); }
        let (dev, ino, mode) = physical(&facts);
        Ok(Identity { dev: dev.to_string(), ino: ino.to_string(), mode: u64::from(mode) })
    }
}

struct Layout { directory: PathBuf, anchor: PathBuf, volume: PathBuf, root: PathBuf, receipt: PathBuf }

fn layout(directory: &Path) -> Layout {
    Layout { directory: directory.to_path_buf(), anchor: directory.join(name(protocol("anchor"))), volume: directory.join(name(protocol("volume"))), root: directory.join(name(protocol("root"))), receipt: directory.join(name(growth("receipt"))) }
}

/// 📎️ Reads the anchor beside a partition directory.
pub fn read_anchor_file(files: &dyn Files, directory: &Path) -> Result<Anchor, String> {
    let bytes = files.read(&layout(directory).anchor)?.ok_or("Single bounded directory anchor required")?;
    read_anchor(&bytes)
}

struct Seen { anchor: Anchor, file: (u64, u64, u64), receipt: Json, behind: bool, drift: Vec<&'static str> }

fn identity_json(row: &Identity) -> Json { Json::obj().with("dev", Json::str(row.dev.as_str())).with("ino", Json::str(row.ino.as_str())).with("mode", Json::from(row.mode)) }

fn foreign(receipt: &Json, anchor: &Json) -> String {
    ["en", "de"].map(|language| name(at(growth("refusals"), &["foreign", language])).replace("{receipt}", &receipt.compact()).replace("{anchor}", &anchor.compact())).join(" / ")
}

fn decimal(value: &Json) -> Option<String> {
    value.as_str().map(str::to_owned).or_else(|| value.as_f64().filter(|number| number.fract() == 0.0 && *number >= 0.0).map(|number| (number as u64).to_string()))
}

fn normalized(value: &Json) -> Option<Identity> {
    Some(Identity { dev: decimal(value.get("dev")?)?, ino: decimal(value.get("ino")?)?, mode: value.get("mode")?.as_f64().filter(|mode| mode.fract() == 0.0 && *mode >= 0.0)? as u64 })
}

/// 🧾️ What a reconciliation found: the receipt fields that disagreed with the anchor, the capacity the receipt described and the one that stands (the anchor's).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reconciliation { pub fields: Vec<&'static str>, pub receipt_maximum_bytes: Option<u64>, pub anchor_maximum_bytes: u64 }

fn observe(place: &Layout, files: &dyn Files) -> Result<Seen, String> {
    let damaged = || refuse("damaged");
    let (anchor_bytes, file, receipt_bytes) = (files.read(&place.anchor)?, files.stat(&place.anchor)?, files.read(&place.receipt)?);
    let (Some(anchor_bytes), Some(file), Some(receipt_bytes)) = (anchor_bytes, file, receipt_bytes) else { return Err(damaged()) };
    if receipt_bytes.len() as f64 > growth("maximumReceiptBytes").as_f64().unwrap_or(0.0) { return Err(damaged()); }
    let anchor = read_anchor(&anchor_bytes).map_err(|_| damaged())?;
    let receipt = std::str::from_utf8(&receipt_bytes).ok().and_then(Json::parse).filter(|row| matches!(row, Json::Obj(_))).ok_or_else(damaged)?;
    let named = normalized(receipt.get("mountDirectory").ok_or_else(damaged)?).ok_or_else(damaged)?;
    if named != anchor.underlying { return Err(foreign(&identity_json(&named), &identity_json(&anchor.underlying))); }
    let value = |key: &str| receipt.get(key).and_then(Json::as_f64);
    if value("dev") == Some(file.0 as f64) && value("ino") == Some(file.1 as f64) && value("size") == Some(file.2 as f64) && value("filesystemBytes") == Some(anchor.filesystem_bytes as f64) && value("maximumPhysicalBytes") == Some(anchor.maximum_physical_bytes as f64) {
        return Ok(Seen { anchor, file, receipt, behind: false, drift: Vec::new() });
    }
    match (value("maximumPhysicalBytes"), value("filesystemBytes")) {
        (Some(maximum), Some(filesystem)) if maximum < anchor.maximum_physical_bytes as f64 && filesystem < anchor.filesystem_bytes as f64 => Ok(Seen { anchor, file, receipt, behind: true, drift: Vec::new() }),
        _ => {
            let live: Vec<Identity> = [&place.volume, &place.root].into_iter().filter_map(|path| files.identity(path).ok()).collect();
            if !live.iter().any(|row| *row == anchor.underlying) { return Err(foreign(&identity_json(&named), &live.first().map_or(Json::Null, identity_json))); }
            let expected = [("dev", file.0 as f64), ("ino", file.1 as f64), ("size", file.2 as f64), ("filesystemBytes", anchor.filesystem_bytes as f64), ("maximumPhysicalBytes", anchor.maximum_physical_bytes as f64)];
            let drift = expected.iter().filter(|(key, number)| value(key) != Some(*number)).map(|(key, _)| *key).collect();
            Ok(Seen { anchor, file, receipt, behind: false, drift })
        }
    }
}

fn write_receipt(place: &Layout, seen: &Seen, files: &dyn Files) -> Result<(), String> {
    let next = place.directory.join(name(growth("nextReceipt")));
    let mut receipt = seen.receipt.clone();
    for (key, value) in [("dev", seen.file.0), ("ino", seen.file.1), ("size", seen.file.2), ("filesystemBytes", seen.anchor.filesystem_bytes), ("maximumPhysicalBytes", seen.anchor.maximum_physical_bytes)] { receipt.set(key, Json::from(value)); }
    files.create(&next, format!("{}\n", receipt.compact()).as_bytes())?;
    files.rename(&next, &place.receipt)?;
    files.flush(&place.directory)
}

/// 🧾️ Rewrites the receipt from the anchor when both describe the same live partition and only `dev`, `ino`, `size` or a capacity differ (the anchor, the commit point of every growth, stands); `None` when nothing disagreed; a foreign placeholder or a reborn partition is refused with both values and nothing is changed. Only the exclusive lease holder of the partition may call it.
pub fn reconcile(files: &dyn Files, directory: &Path) -> Result<Option<Reconciliation>, String> {
    let place = layout(directory);
    let seen = observe(&place, files)?;
    if seen.drift.is_empty() { return Ok(None); }
    write_receipt(&place, &seen, files)?;
    Ok(Some(Reconciliation { fields: seen.drift, receipt_maximum_bytes: seen.receipt.get("maximumPhysicalBytes").and_then(Json::as_f64).map(|bytes| bytes as u64), anchor_maximum_bytes: seen.anchor.maximum_physical_bytes }))
}

/// 🪺️ Whether an interrupted growth waits beside a partition: a staging file is left, or the anchor holds a capacity its receipt does not describe yet.
pub fn pending(files: &dyn Files, directory: &Path) -> Result<bool, String> {
    let place = layout(directory);
    for key in ["nextAnchor", "nextReceipt"] { if files.stat(&directory.join(name(growth(key))))?.is_some() { return Ok(true); } }
    Ok(observe(&place, files).is_ok_and(|seen| seen.behind))
}

/// 🛟️ Finishes or undoes an interrupted growth; only the exclusive lease holder of the partition may call it. Every step is idempotent, so a crash inside recovery is recovered by running it again.
pub fn recover(files: &dyn Files, directory: &Path) -> Result<Recovery, String> {
    let place = layout(directory);
    let mut outcome = Recovery::Clean;
    for key in ["nextAnchor", "nextReceipt"] {
        let path = directory.join(name(growth(key)));
        if files.stat(&path)?.is_some() { files.remove(&path)?; outcome = Recovery::RolledBack; }
    }
    let seen = observe(&place, files)?;
    if seen.behind { write_receipt(&place, &seen, files)?; return Ok(Recovery::Completed); }
    if outcome != Recovery::Clean { files.flush(directory)?; }
    Ok(outcome)
}

fn step_reconciled(control: &Control<'_>, label: &str, done: &Reconciliation) { (control.progress)(&format!("storage-reconciled:{label}:{}", done.fields.join(","))); }

/// 🌱️ Raises the declared capacity of an idle partition to `capacity_bytes`: stage the new anchor and make it durable, rename it over the old one (the commit), then derive the receipt from it. Cancellation is honored until the commit, never after it. Returns the capacity before and after.
pub fn grow_directory(files: &dyn Files, directory: &Path, capacity_bytes: u64, control: &Control, label: &str) -> Result<(u64, u64), String> {
    let place = layout(directory);
    let step = |done: u64| (control.progress)(&format!("storage-grow:{label}:{done}/{}", total()));
    let next = directory.join(name(growth("nextAnchor")));
    control.check()?;
    step(0);
    recover(files, directory)?;
    if let Some(done) = reconcile(files, directory)? { step_reconciled(control, label, &done); }
    let before = observe(&place, files)?;
    let from = before.anchor.maximum_physical_bytes;
    if before.behind { return Err(refuse("damaged")); }
    if capacity_bytes % unit() != 0 || capacity_bytes <= from { return Err(refuse("target")); }
    let bytes = anchor_bytes(&Anchor { filesystem_bytes: capacity_bytes - unit(), maximum_physical_bytes: capacity_bytes, ..before.anchor.clone() })?;
    let committed = (|| { files.create(&next, &bytes)?; step(1); control.check()?; files.rename(&next, &place.anchor) })();
    if let Err(error) = committed { let _ = files.remove(&next); return Err(error); }
    let settled = (|| { files.flush(directory)?; step(2); write_receipt(&place, &observe(&place, files)?, files) })();
    if let Err(error) = settled { recover(files, directory).map_err(|second| format!("Directory growth committed but not settled: {error}; {second}"))?; }
    step(3);
    step(total());
    Ok((from, capacity_bytes))
}

/// 🧭️ What one pass knows of a directory partition before it decides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facts { pub capacity_bytes: f64, pub need_bytes: f64, pub declared_bytes: f64, pub host_share_percent: f64, pub host_free_bytes: Option<f64>, pub used_bytes: f64 }

/// 🧭️ What one pass does about the capacity of a directory partition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Decision { None, Grow(f64), Small(&'static str) }

/// 🧭️ Nothing when no need is declared or the capacity holds it; `Grow` to the capacity a new image of this host would be born with; `Small` when no larger capacity is allowed (`declared`) or the host cannot hold what the partition may still add (`host-short`). Pure and language-agnostic.
pub fn decide(facts: &Facts) -> Decision {
    if facts.need_bytes <= 0.0 || facts.capacity_bytes >= facts.need_bytes { return Decision::None; }
    let target = host_share_capacity(facts.declared_bytes, facts.host_share_percent, facts.host_free_bytes.unwrap_or(0.0), facts.need_bytes);
    if target <= facts.capacity_bytes { return Decision::Small("declared"); }
    if facts.host_free_bytes.is_some_and(|free| free < target - facts.used_bytes) { return Decision::Small("host-short"); }
    Decision::Grow(target)
}

/// 🗺️ One directory partition of the budget policy as the pass sees it: its materialized directory, declared capacity, host share and the bytes its writers need on this platform (0 for none).
#[derive(Clone, Debug)]
pub struct Partition { pub id: String, pub directory: PathBuf, pub capacity_bytes: u64, pub host_share_percent: u64, pub need_bytes: u64 }

/// 🔌️ What the pass reads from the world: free host bytes of a partition, the bytes inside a tree (measured fresh, cancellable), the effects and the exclusive image lease.
pub trait World: Sync {
    fn host_free_bytes(&self, directory: &Path) -> Option<u64>;
    fn used_bytes(&self, tree: &Path, maximum_physical_bytes: u64, control: &Control<'_>) -> Result<u64, String>;
    fn files(&self) -> &dyn Files;
    fn lease(&self) -> &dyn ImageLease;
}

/// 🪪️ Whether `row` is the original placeholder named by the anchor: the inode and the file type decide, the device only has to be the device of the partition itself and the permission bits may drift (the rule of `nativeDirectoryHoldsPlaceholderV1`).
fn holds_placeholder(row: &Identity, held: &Identity, home: &str) -> bool {
    row == held || row.ino == held.ino && row.dev == home && row.mode & 0o170000 == held.mode & 0o170000
}

fn used_directory_bytes(world: &dyn World, directory: &Path, anchor: &Anchor, control: &Control<'_>) -> Result<u64, String> {
    let (place, files) = (layout(directory), world.files());
    let (root, volume) = (files.identity(&place.root)?, files.identity(&place.volume)?);
    if root.dev != volume.dev || root.ino == volume.ino { return Err("Two distinct same-device partition directories required".into()); }
    let home = files.identity(&place.directory)?.dev;
    let tree = if holds_placeholder(&volume, &anchor.underlying, &home) { &place.root } else if holds_placeholder(&root, &anchor.underlying, &home) { &place.volume } else { return Err("Original underlying placeholder directory required".into()) };
    world.used_bytes(tree, anchor.maximum_physical_bytes, control)
}

fn small_row(id: &str, capacity: u64, need: u64, host: Option<u64>) -> Row {
    let free = host.map_or_else(|| Json::str("?"), |free| Json::from(free / MIB));
    Row::skipped(id, "small", "small", Json::obj().with("image", Json::str(id)).with("from", Json::from(capacity / MIB)).with("needed", Json::from(need.div_ceil(MIB))).with("free", free))
}

fn grow_partition(part: &Partition, dry_run: bool, world: &dyn World, control: &Control<'_>, audit: &mut Vec<Row>) -> Result<Option<Row>, String> {
    let (id, files) = (part.id.as_str(), world.files());
    if !part.directory.exists() { return Ok(None); }
    let directory = std::fs::canonicalize(&part.directory).map_err(|error| error.to_string())?;
    let Ok(anchor) = read_anchor_file(files, &directory) else { return Ok(None) };
    let need = part.need_bytes;
    let is_pending = pending(files, &directory)?;
    let short = need > 0 && anchor.maximum_physical_bytes < need;
    if !is_pending && !short { return Ok(None); }
    let host = world.host_free_bytes(&directory);
    let used = if short { used_directory_bytes(world, &directory, &anchor, control)? } else { 0 };
    let decide_at = |capacity: u64| decide(&Facts { capacity_bytes: capacity as f64, need_bytes: need as f64, declared_bytes: part.capacity_bytes as f64, host_share_percent: part.host_share_percent as f64, host_free_bytes: host.map(|free| free as f64), used_bytes: used as f64 });
    if matches!(decide_at(anchor.maximum_physical_bytes), Decision::Small(_)) { return Ok(Some(small_row(id, anchor.maximum_physical_bytes, need, host))); }
    if dry_run { return Ok(Some(Row::Grown { id: id.to_owned(), added_bytes: 0 })); }
    let held = world.lease().try_exclusive(id, &part.directory)?;
    if matches!(held, Leased::Busy) { return Ok(Some(Row::skipped(id, "held", "held", Json::obj().with("image", Json::str(id))))); }
    let recovered = recover(files, &directory)?;
    if let Some(done) = reconcile(files, &directory)? {
        audit.push(Row::skipped(id, "reconciled", "receiptReconciled", Json::obj().with("image", Json::str(id)).with("fields", Json::str(done.fields.join(", ").as_str())).with("from", Json::from(done.anchor_maximum_bytes / MIB))));
    }
    let current = read_anchor_file(files, &directory)?.maximum_physical_bytes;
    match decide_at(current) {
        Decision::Grow(target) => { let (from, to) = grow_directory(files, &directory, target as u64, control, id)?; Ok(Some(Row::Grown { id: id.to_owned(), added_bytes: to - from })) }
        Decision::Small(_) => Ok(Some(small_row(id, current, need, host))),
        Decision::None if recovered == Recovery::Clean => Ok(None),
        Decision::None => {
            let values = Json::obj().with("image", Json::str(id)).with("from", Json::from(current / MIB)).with("to", Json::from(current / MIB));
            Ok(Some(Row::skipped(id, "recovered", if recovered == Recovery::Completed { "recoveredForward" } else { "recoveredBack" }, values)))
        }
    }
}

/// 🌿️ Raises the directory partitions that hold less than the declared need of the platform, each under its exclusive lease (tried once), finishes or undoes a growth a crash interrupted and keeps every byte of content. A host that cannot hold the larger capacity names the partition `small`. A dry run only names them. Only cancellation fails the pass; every other failure is a `failed` row.
pub fn grow_directories(partitions: &[Partition], dry_run: bool, world: &dyn World, control: &Control<'_>) -> Result<Vec<Row>, String> {
    let mut rows = Vec::new();
    for part in partitions {
        control.check()?;
        match grow_partition(part, dry_run, world, control, &mut rows) {
            Ok(Some(row)) => rows.push(row),
            Ok(None) => {}
            Err(error) => { control.check()?; rows.push(Row::failed(&part.id, &error, 300)); }
        }
    }
    Ok(rows)
}

#[cfg(unix)]
fn allocation(facts: &std::fs::Metadata) -> (u64, Option<(u64, u64)>) { use std::os::unix::fs::MetadataExt; (facts.blocks() * 512, (facts.is_file() && facts.nlink() > 1).then(|| (facts.dev(), facts.ino()))) }
#[cfg(not(unix))]
fn allocation(facts: &std::fs::Metadata) -> (u64, Option<(u64, u64)>) { (facts.len(), None) }

fn usage(key: &str) -> u64 { at(protocol("usage"), &[key]).as_f64().unwrap_or(0.0) as u64 }

/// 📏️ The physical bytes below a tree, measured fresh: allocated blocks of every entry, links not followed, a hard link counted once, a vanished entry skipped; the entry bound is what the envelope can store at one entry per allocation unit times a slack factor, never below the floor of the protocol. Cancellation stops the walk at the next entry.
pub fn measure_usage(tree: &Path, maximum_physical_bytes: u64, control: &Control<'_>) -> Result<u64, String> {
    let bound = protocol("maximumEntries").as_f64().unwrap_or(0.0) as u64;
    let bound = bound.max(maximum_physical_bytes.div_ceil(usage("blockBytes").max(1)) * usage("entryFactor"));
    let depth_bound = protocol("maximumDepth").as_f64().unwrap_or(64.0) as usize;
    let (mut seen, mut stack, mut bytes, mut entries) = (std::collections::HashSet::new(), vec![(tree.to_path_buf(), 0usize)], 0u64, 0u64);
    while let Some((path, depth)) = stack.pop() {
        control.check()?;
        let facts = match std::fs::symlink_metadata(&path) { Ok(facts) => facts, Err(error) if depth > 0 && matches!(error.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory) => continue, Err(error) => return Err(error.to_string()) };
        entries += 1;
        if entries > bound { return Err("Directory usage entry bound exceeded".into()); }
        let (allocated, link) = allocation(&facts);
        if let Some(key) = link { if !seen.insert(key) { continue; } }
        bytes += allocated;
        if facts.is_dir() {
            if depth >= depth_bound { return Err("Directory usage depth bound exceeded".into()); }
            match std::fs::read_dir(&path) {
                Ok(names) => stack.extend(names.flatten().map(|name| (name.path(), depth + 1))),
                Err(error) if matches!(error.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory) => {}
                Err(error) => return Err(error.to_string()),
            }
        }
    }
    Ok(bytes)
}
