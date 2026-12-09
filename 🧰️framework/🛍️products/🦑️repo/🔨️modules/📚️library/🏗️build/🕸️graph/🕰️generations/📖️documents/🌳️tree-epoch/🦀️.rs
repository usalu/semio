//! 🔢️ Reader of the replica daemon's tree epoch (`.cache/f/tree-epoch.json`): while the epoch of a live daemon is unchanged, the implementation digest of the previous capture still holds and the stat walk is skipped.
//! @see ../../../../../../🤝️shared-worktree/🔁️replica/🏃️daemon/🔢️epoch/🧬️schema/🔣️.json

use semio_framework_hash::sha256_hex;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MAXIMUM_AGE_MILLISECONDS: u64 = 15000;

/// 📄️ The record of the daemon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record { pub pid: u64, pub start_ms: u64, pub epoch: u64, pub running: bool, pub wall_ms: u64 }

impl Record {
    /// 🪪️ Whether another record carries the same daemon process and the same epoch; the heartbeat time is allowed to differ.
    pub fn holds(&self, other: &Record) -> bool { (self.pid, self.start_ms, self.epoch) == (other.pid, other.start_ms, other.epoch) }
}

/// 📖️ Reads the record under a checkout; an absent or damaged file is `None`.
pub fn read(worktree: &Path) -> Option<Record> {
    let value: Value = serde_json::from_str(&std::fs::read_to_string(worktree.join(".cache").join("f").join("tree-epoch.json")).ok()?).ok()?;
    if value["version"] != 1 || value["origin"].as_str().is_none_or(str::is_empty) { return None; }
    let number = |key: &str| value[key].as_u64();
    Some(Record {
        pid: number("pid").filter(|pid| *pid >= 1)?, start_ms: number("startMs")?, epoch: number("epoch").filter(|epoch| *epoch >= 1)?,
        running: match value["state"].as_str()? { "running" => true, "stopped" => false, _ => return None }, wall_ms: number("wallMs")?,
    })
}

/// 🛡️ Whether the epoch of the record may be taken as the truth about the tree.
pub fn trusted(record: &Record, now: u64, alive: bool) -> bool {
    record.running && alive && record.wall_ms <= now && now - record.wall_ms <= MAXIMUM_AGE_MILLISECONDS
}

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64) }

/// 🫀️ The record of the daemon when it is trusted right now: running, fresh and the very process that started it.
pub fn live(worktree: &Path) -> Option<Record> {
    let record = read(worktree)?;
    let alive = semio_framework_process_identity::process_start(record.pid) == Some(record.start_ms);
    trusted(&record, now(), alive).then_some(record)
}

/// 🧠️ What an earlier capture learned, bound to the epoch it was made under and to the inputs the epoch does not cover.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Memo { pub pid: u64, pub start_ms: u64, pub epoch: u64, pub outside: String, pub digest: String }

impl Memo {
    pub fn under(record: &Record, outside: &str, digest: &str) -> Self {
        Self { pid: record.pid, start_ms: record.start_ms, epoch: record.epoch, outside: outside.to_owned(), digest: digest.to_owned() }
    }

    /// ✅️ The remembered digest still holds only for the identical `(pid, startMs, epoch)` of a trusted record and unchanged outside inputs.
    pub fn holds(&self, record: &Record, outside: &str) -> bool {
        self.outside == outside && (self.pid, self.start_ms, self.epoch) == (record.pid, record.start_ms, record.epoch)
    }

    fn encode(&self) -> String { format!("{}\t{}\t{}\t{}\t{}\n", self.pid, self.start_ms, self.epoch, self.digest, self.outside) }

    fn decode(text: &str) -> Option<Self> {
        let mut parts = text.trim_end_matches('\n').splitn(5, '\t');
        let number = |part: Option<&str>| part?.parse::<u64>().ok();
        let (pid, start_ms, epoch) = (number(parts.next())?, number(parts.next())?, number(parts.next())?);
        let digest = parts.next().filter(|digest| digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit()))?;
        Some(Self { pid, start_ms, epoch, outside: parts.next()?.to_owned(), digest: digest.to_owned() })
    }
}

/// 🗃️ Where the memo of one workspace lives.
pub fn file(directory: &Path, workspace: &Path) -> PathBuf {
    directory.join(format!("{}.tsv", &sha256_hex(workspace.as_os_str().as_encoded_bytes())[..16]))
}

/// 📖️ Loads the memo of a workspace.
pub fn recall(directory: &Path, workspace: &Path) -> Option<Memo> { Memo::decode(&std::fs::read_to_string(file(directory, workspace)).ok()?) }

/// 💾️ Remembers atomically; failures only cost the next read its speed.
pub fn remember(directory: &Path, workspace: &Path, memo: &Memo) {
    if std::fs::create_dir_all(directory).is_err() { return; }
    let target = file(directory, workspace);
    let temporary = target.with_extension(format!("{}.tmp", std::process::id()));
    if std::fs::write(&temporary, memo.encode()).is_ok() && std::fs::rename(&temporary, &target).is_err() { let _ = std::fs::remove_file(&temporary); }
}

/// 🧾️ A stat fingerprint of everything below a directory that the tree epoch does not cover (the machine-local receipts).
pub fn outside(directory: &Path) -> Option<String> {
    let mut rows = Vec::new();
    let mut pending = vec![directory.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in std::fs::read_dir(&next).ok()? {
            let entry = entry.ok()?;
            let metadata = entry.metadata().ok()?;
            if metadata.is_dir() { pending.push(entry.path()); continue; }
            let modified = metadata.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
            rows.push(format!("{}:{}:{modified}", entry.path().strip_prefix(directory).ok()?.display(), metadata.len()));
        }
    }
    rows.sort();
    Some(sha256_hex(rows.join("\n").as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../../../../🤝️shared-worktree/🔁️replica/🏃️daemon/🔢️epoch/🧪️tests/🧫️fixtures/🔣️.json");
    const DIGEST: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    fn record(epoch: u64) -> Record { Record { pid: 4913, start_ms: 1000, epoch, running: true, wall_ms: 5000 } }

    #[test]
    fn trust_follows_the_vectors_shared_with_the_daemon() {
        let vectors: Value = serde_json::from_str(VECTORS).unwrap();
        assert_eq!(vectors["policy"]["maximumAgeMilliseconds"], MAXIMUM_AGE_MILLISECONDS);
        for case in vectors["trust"].as_array().unwrap() {
            let fields = &case["record"];
            let record = Record { pid: 1, start_ms: 0, epoch: 1, running: fields["state"] == "running", wall_ms: fields["wallMs"].as_u64().unwrap() };
            assert_eq!(trusted(&record, case["now"].as_u64().unwrap(), case["alive"].as_bool().unwrap()), case["trusted"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn the_record_is_read_as_written_and_a_damaged_or_foreign_file_is_none() {
        let root = std::env::temp_dir().join(format!("tree-epoch-read-{}", std::process::id()));
        let directory = root.join(".cache").join("f");
        std::fs::create_dir_all(&directory).unwrap();
        assert_eq!(read(&root), None);
        let write = |text: &str| std::fs::write(directory.join("tree-epoch.json"), text).unwrap();
        write(r#"{"version":1,"origin":"g1-m03","pid":4913,"startMs":1000,"epoch":7,"state":"running","wallMs":5000}"#);
        assert_eq!(read(&root), Some(record(7)));
        write(r#"{"version":1,"origin":"g1-m03","pid":4913,"startMs":1000,"epoch":7,"state":"stopped","wallMs":5000}"#);
        assert!(!read(&root).unwrap().running);
        for damaged in ["{", r#"{"version":2,"origin":"a","pid":1,"startMs":0,"epoch":1,"state":"running","wallMs":0}"#, r#"{"version":1,"origin":"a","pid":1,"startMs":0,"epoch":0,"state":"running","wallMs":0}"#] {
            write(damaged);
            assert_eq!(read(&root), None);
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_memo_holds_only_for_the_identical_epoch_process_and_outside_inputs() {
        let memo = Memo::under(&record(7), "receipts", DIGEST);
        assert!(memo.holds(&record(7), "receipts"));
        assert!(!memo.holds(&record(8), "receipts"));
        assert!(!memo.holds(&record(6), "receipts"));
        assert!(!memo.holds(&Record { pid: 4914, ..record(7) }, "receipts"));
        assert!(!memo.holds(&Record { start_ms: 1001, ..record(7) }, "receipts"));
        assert!(!memo.holds(&record(7), "other receipts"));
    }

    #[test]
    fn a_memo_survives_a_process_and_a_damaged_one_is_forgotten() {
        let root = std::env::temp_dir().join(format!("tree-epoch-memo-{}", std::process::id()));
        let workspace = Path::new("/work/space");
        assert_eq!(recall(&root, workspace), None);
        let memo = Memo::under(&record(7), "receipts", DIGEST);
        remember(&root, workspace, &memo);
        assert_eq!(recall(&root, workspace), Some(memo.clone()));
        assert_eq!(recall(&root, Path::new("/work/other")), None);
        std::fs::write(file(&root, workspace), "1\t2\t3\tshort\tx\n").unwrap();
        assert_eq!(recall(&root, workspace), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_outside_fingerprint_changes_with_a_file_and_is_absent_without_the_directory() {
        let root = std::env::temp_dir().join(format!("tree-epoch-outside-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("one"), "a").unwrap();
        let first = outside(&root).unwrap();
        assert_eq!(outside(&root).unwrap(), first);
        std::fs::write(root.join("two"), "b").unwrap();
        assert_ne!(outside(&root).unwrap(), first);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(outside(&root), None);
    }
}
