//! 📏️ The shard-aware image measure: the live shards of a partition (the fold of its event log), the partition seen as one (the aggregate) and the volume facts the collector decides on.
//! @see ../🧬️schema/🔣️.json

use super::policy;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

fn number(name: &str) -> u64 { policy()["measure"][name].as_u64().expect("measure policy number") }

/// 📜️ One event of the shard log.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Event {
    #[serde(rename_all = "camelCase")]
    Born { id: String, key: String, root: u64, path: String, capacity_bytes: u64, at_ms: u64 },
    #[serde(rename_all = "camelCase")]
    Grown { id: String, capacity_bytes: u64, at_ms: u64 },
    #[serde(rename_all = "camelCase")]
    Shrunk { id: String, capacity_bytes: u64, at_ms: u64 },
    #[serde(rename_all = "camelCase")]
    Retired { id: String, at_ms: u64 },
}

/// 🧾️ One live shard.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Record { pub id: String, pub key: String, pub root: u64, pub path: String, pub capacity_bytes: u64 }

/// 🚫️ Why a log does not fold: the message key of the refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal(pub &'static str);

fn closed(event: &Event) -> bool {
    let id = |id: &str| (1..=number("idMaximum") as usize).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit());
    let capacity = |bytes: u64| bytes >= number("minimumCapacityBytes");
    match event {
        Event::Born { id: name, key, root, path, capacity_bytes, .. } => id(name) && capacity(*capacity_bytes) && *root <= number("rootMaximum") && (1..=number("keyMaximum") as usize).contains(&key.chars().count()) && (1..=number("pathMaximum") as usize).contains(&path.chars().count()),
        Event::Grown { id: name, capacity_bytes, .. } | Event::Shrunk { id: name, capacity_bytes, .. } => id(name) && capacity(*capacity_bytes),
        Event::Retired { id: name, .. } => id(name),
    }
}

/// 🧮️ Folds the event log into the live shards. A repeated birth of the same key is idempotent; a different key under a live id and a change or retirement of an unknown id are refusals.
pub fn fold(events: &[Event]) -> Result<BTreeMap<String, Record>, Refusal> {
    let mut live = BTreeMap::new();
    for event in events {
        if !closed(event) { return Err(Refusal("closed-image-shard-event-required")); }
        match event {
            Event::Born { id, key, root, path, capacity_bytes, .. } => match live.get(id) {
                Some(Record { key: before, .. }) if before != key => return Err(Refusal("image-shard-id-belongs-to")),
                Some(_) => {}
                None => { live.insert(id.clone(), Record { id: id.clone(), key: key.clone(), root: *root, path: path.clone(), capacity_bytes: *capacity_bytes }); }
            },
            Event::Grown { id, capacity_bytes, .. } => match live.get_mut(id) {
                None => return Err(Refusal("live-image-shard-required-to-grow")),
                Some(record) => if *capacity_bytes > record.capacity_bytes { record.capacity_bytes = *capacity_bytes },
            },
            Event::Shrunk { id, capacity_bytes, .. } => match live.get_mut(id) {
                None => return Err(Refusal("live-image-shard-required-to-shrink")),
                Some(record) => if *capacity_bytes < record.capacity_bytes { record.capacity_bytes = *capacity_bytes },
            },
            Event::Retired { id, .. } => if live.remove(id).is_none() { return Err(Refusal("live-image-shard-required-to-retire")); },
        }
    }
    Ok(live)
}

/// 📖️ Reads the event log of a partition; a torn last line is ignored, a missing file is an empty log, anything else invalid is `None`.
pub fn read_ledger(directory: &Path) -> Option<Vec<Event>> {
    let text = match std::fs::read_to_string(directory.join(policy()["measure"]["ledgerFile"].as_str().expect("ledger file"))) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(Vec::new()),
        Err(_) => return None,
    };
    let mut lines: Vec<&str> = text.split('\n').collect();
    lines.pop();
    let lines: Vec<&str> = lines.into_iter().filter(|line| !line.is_empty()).collect();
    if lines.len() as u64 > number("maximumLedgerEvents") { return None; }
    lines.iter().map(|line| serde_json::from_str::<Event>(line).ok()).collect()
}

/// 🧭️ The sharded partition a path lives in: the first ancestor named like the mount directory whose parent holds a shard log.
pub fn partition_of(path: &Path) -> Option<PathBuf> {
    let mount = policy()["measure"]["mountDirectory"].as_str().expect("mount directory");
    let ledger = policy()["measure"]["ledgerFile"].as_str().expect("ledger file");
    path.ancestors().find(|at| at.file_name().is_some_and(|name| name == mount) && at.parent().is_some_and(|parent| parent.join(ledger).is_file())).and_then(Path::parent).map(Path::to_path_buf)
}

/// 📊️ What one image of the partition holds right now; `volume` names the host volume that holds its backing.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Measure { pub id: String, pub volume: String, pub capacity_bytes: u64, pub used_bytes: u64, pub allocated_bytes: u64, pub host_free_bytes: u64 }

/// 📊️ The free bytes of one image inside the aggregate.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Row { pub id: String, pub free_bytes: u64 }

/// 📊️ The partition seen as one.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Aggregate { pub shards: u64, pub capacity_bytes: u64, pub used_bytes: u64, pub allocated_bytes: u64, pub slack_bytes: u64, pub free_bytes: u64, pub host_free_bytes: u64, pub rows: Vec<Row> }

/// 📊️ Adds the images up: capacity, used and allocated bytes add; the free bytes of the images on one host volume are capped once by that volume's free bytes.
pub fn aggregate(rows: &[Measure]) -> Aggregate {
    let mut volumes: HashMap<&str, (u64, u64)> = HashMap::new();
    for row in rows {
        let inside = row.capacity_bytes.saturating_sub(row.used_bytes);
        let entry = volumes.entry(row.volume.as_str()).or_insert((0, u64::MAX));
        *entry = (entry.0 + inside, entry.1.min(row.host_free_bytes));
    }
    Aggregate {
        shards: rows.len() as u64,
        capacity_bytes: rows.iter().map(|row| row.capacity_bytes).sum(),
        used_bytes: rows.iter().map(|row| row.used_bytes).sum(),
        allocated_bytes: rows.iter().map(|row| row.allocated_bytes).sum(),
        slack_bytes: rows.iter().map(|row| row.allocated_bytes.saturating_sub(row.used_bytes)).sum(),
        free_bytes: volumes.values().map(|(free, host)| *free.min(host)).sum(),
        host_free_bytes: volumes.values().map(|(_, host)| *host).sum(),
        rows: rows.iter().map(|row| Row { id: row.id.clone(), free_bytes: row.capacity_bytes.saturating_sub(row.used_bytes).min(volumes[row.volume.as_str()].1) }).collect(),
    }
}

/// 📏️ The volume facts the collector decides on for a sharded partition: the budget is the volume, the free bytes what the budget leaves, never more than the honest free bytes of the aggregate.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Facts { pub volume_bytes: u64, pub free_bytes: u64 }

pub fn volume_facts(aggregate: &Aggregate, budget_bytes: u64) -> Facts {
    let volume_bytes = (if budget_bytes > 1 { aggregate.capacity_bytes.min(budget_bytes) } else { aggregate.capacity_bytes }).max(1);
    Facts { volume_bytes, free_bytes: aggregate.free_bytes.min(volume_bytes.saturating_sub(aggregate.used_bytes)) }
}

/// 🧾️ A refusal as the vector answer.
pub fn refusal_value(refusal: &Refusal) -> Value { serde_json::json!({"error": refusal.0}) }

/// 🗂️ Where one image lives: its backing file and the mount point of its filesystem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout { pub id: String, pub image: PathBuf, pub mount_point: PathBuf }

fn text(name: &str) -> String { policy()["measure"][name].as_str().expect("measure policy text").to_owned() }

/// 🗂️ Every image of a partition, the home image first and then the live shards by id: the home image is the partition directory itself mounted at `<directory>/m`, a shard lives in `<directory>/s/<id>` and mounts at the logical path of its key below the home mount.
pub fn layouts(directory: &Path, live: &BTreeMap<String, Record>) -> Vec<Layout> {
    let mount = text("mountDirectory");
    let mut all = vec![Layout { id: text("homeId"), image: directory.join(text("imageName")), mount_point: directory.join(&mount) }];
    all.extend(live.values().map(|record| Layout { id: record.id.clone(), image: directory.join(text("shardDirectory")).join(&record.id).join(text("imageName")), mount_point: record.path.split('/').fold(directory.join(&mount), |path, part| path.join(part)) }));
    all
}

/// 🪟️ The facts of one mounted image: capacity and used bytes of its filesystem (`full` asks `diskutil` for the bytes the volume really uses, the cheap form takes capacity less available), the host blocks of its backing, the host volume that holds the backing and that volume's free bytes. `None` when the image is not mounted or not measurable.
pub fn image(run: &dyn Fn(&str, &[String]) -> Result<String, String>, layout: &Layout, full: bool, darwin: bool) -> Option<Measure> {
    use std::os::unix::fs::MetadataExt;
    let backing = std::fs::symlink_metadata(&layout.image).ok()?;
    let mount = layout.mount_point.to_str()?;
    let real = std::fs::canonicalize(&layout.mount_point).ok()?;
    let facts = super::host::measure(run, mount, real.to_str()?, full && darwin)?;
    let host = super::host::measure(run, layout.image.parent()?.to_str()?, layout.image.parent()?.to_str()?, false)?;
    Some(Measure { id: layout.id.clone(), volume: backing.dev().to_string(), capacity_bytes: facts.capacity_bytes, used_bytes: if full { facts.used_bytes } else { facts.capacity_bytes.saturating_sub(facts.available_bytes) }, allocated_bytes: backing.blocks() * number("sectorBytes"), host_free_bytes: host.available_bytes })
}

/// 📊️ The partition seen as one: the aggregate of the home image and every live shard by the cheap measure; `None` when the path is not in a sharded partition, no shard is live or one image cannot be measured.
pub fn partition(run: &dyn Fn(&str, &[String]) -> Result<String, String>, path: &Path, darwin: bool) -> Option<Aggregate> { partition_measures(run, path, darwin).map(|(aggregate, _)| aggregate) }

/// 🌊️ The most any image of a partition must free: every image is judged by its own capacity and free bytes (capped by its host volume), the worst need counts.
pub fn worst_need_bytes(rows: &[Measure], aggregate: &Aggregate) -> u64 {
    rows.iter().zip(&aggregate.rows).map(|(row, free)| super::watch::need_bytes(row.capacity_bytes, free.free_bytes)).max().unwrap_or(0)
}

/// 📊️ [`partition`] with the measures of its images, in the order of the aggregate rows.
pub fn partition_measures(run: &dyn Fn(&str, &[String]) -> Result<String, String>, path: &Path, darwin: bool) -> Option<(Aggregate, Vec<Measure>)> {
    let directory = partition_of(path)?;
    let live = fold(&read_ledger(&directory)?).ok()?;
    if live.is_empty() { return None; }
    let rows: Option<Vec<Measure>> = layouts(&directory, &live).iter().map(|layout| image(run, layout, false, darwin)).collect();
    let rows = rows?;
    Some((aggregate(&rows), rows))
}
