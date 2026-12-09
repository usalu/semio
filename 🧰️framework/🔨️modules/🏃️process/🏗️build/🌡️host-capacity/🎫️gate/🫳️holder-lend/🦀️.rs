//! 🫳️ The lending rule of the holder of a retained grant: its reservation is lent while every process below the holder sits in a declared wait (image attach, lease queue, claim, headroom, capacity queue) and taken back as soon as one of them runs again.
//! Twin of `hostHolderLendActionV1` and `hostTreeWaitsV1` of the TypeScript gate; both are compared with the vectors of the Python oracle.
//! @see ../../🧪️tests/🫳️holder-lend/🐍️oracle/🐍️.py

use serde_json::Value;
use std::{collections::BTreeMap, fs, path::Path};

const MAXIMUM_DEPTH: usize = 64;
const MAXIMUM_PROCESSES: usize = 65_536;
const MAXIMUM_MARKER_BYTES: u64 = 4096;

/// 🧾 What the holder knows at one beat.
pub struct Facts { pub lent: bool, pub retained: bool, pub own: u64, pub tree_since: u64, pub at: u64, pub since_ms: u64, pub lend_after_ms: u64, pub rebuild_booked: bool }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action { Lend, Resume, Keep }

/// 🫳️ Lends, resumes or keeps; the children are asked only when the rule needs them.
pub fn action(facts: &Facts, childless: impl FnOnce() -> bool) -> Action {
    if facts.rebuild_booked { return Action::Keep; }
    let waits = facts.tree_since > 0;
    let episode = facts.own.max(if waits { facts.at.saturating_sub(facts.tree_since).max(1) } else { 0 });
    if facts.lent {
        if episode == 0 { return Action::Resume; }
        return if !waits && (facts.retained || !childless()) { Action::Resume } else { Action::Keep };
    }
    if episode.min(facts.since_ms) < facts.lend_after_ms { return Action::Keep; }
    if waits || !facts.retained && childless() { Action::Lend } else { Action::Keep }
}

pub type Children = BTreeMap<u64, Vec<u64>>;

/// 🛌️ Since when the whole tree below `root` only waits (0 when it does not, or when `root` has no child).
pub fn tree_waits(children: &Children, root: u64, markers: &BTreeMap<u64, u64>) -> u64 {
    fn since(children: &Children, markers: &BTreeMap<u64, u64>, pid: u64, depth: usize) -> u64 {
        if depth > MAXIMUM_DEPTH { return 0; }
        let own = markers.get(&pid).copied();
        let kids = children.get(&pid).map_or(&[][..], Vec::as_slice);
        if kids.is_empty() { return own.unwrap_or(0); }
        let mut earliest = own.unwrap_or(u64::MAX);
        for kid in kids {
            let value = since(children, markers, *kid, depth + 1);
            if value == 0 { return 0; }
            earliest = earliest.min(value);
        }
        earliest
    }
    let direct = children.get(&root).map_or(&[][..], Vec::as_slice);
    if direct.is_empty() { return 0; }
    let mut earliest = u64::MAX;
    for kid in direct {
        let value = since(children, markers, *kid, 0);
        if value == 0 { return 0; }
        earliest = earliest.min(value);
    }
    earliest
}

/// 🌳️ The child lists of the live process table; `None` when it cannot be read, so nothing is ever lent on a guess. The listing process this call spawns is no member of the table: it is a running child of the caller that declares no wait and would keep every holder from seeing its tree wait.
pub fn children_table() -> Option<Children> {
    let mut table = Children::new();
    let mut add = |pid: u64, parent: u64| table.entry(parent).or_default().push(pid);
    #[cfg(target_os = "linux")]
    {
        let mut seen = 0usize;
        for entry in fs::read_dir("/proc").ok()?.flatten() {
            let Some(pid) = entry.file_name().to_str().and_then(|name| name.parse::<u64>().ok()) else { continue };
            seen += 1;
            if seen > MAXIMUM_PROCESSES { return None; }
            let Ok(stat) = fs::read_to_string(format!("/proc/{pid}/stat")) else { continue };
            let Some((_, rest)) = stat.rsplit_once(')') else { continue };
            if let Some(parent) = rest.split_whitespace().nth(1).and_then(|field| field.parse::<u64>().ok()) { add(pid, parent); }
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        use std::process::{Command, Stdio};
        let mut command = if cfg!(windows) {
            let mut command = Command::new("powershell.exe");
            command.args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", "Get-CimInstance Win32_Process | ForEach-Object { \"$($_.ProcessId) $($_.ParentProcessId)\" }"]);
            command
        } else {
            let mut command = Command::new("ps");
            command.args(["-axo", "pid=,ppid="]).env("LC_ALL", "C");
            command
        };
        let child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
        let sampler = u64::from(child.id());
        let output = child.wait_with_output().ok()?;
        if !output.status.success() { return None; }
        for line in String::from_utf8_lossy(&output.stdout).lines().take(MAXIMUM_PROCESSES) {
            let mut fields = line.split_whitespace().map(str::parse::<u64>);
            if let (Some(Ok(pid)), Some(Ok(parent))) = (fields.next(), fields.next()) { if pid != sampler { add(pid, parent); } }
        }
    }
    Some(table)
}

/// 👀️ The processes that wait under one grant and since when: a marker names the pid and the start of its process, the marker of a killed process never counts a later process that reuses the pid.
pub fn markers(grants: &Path, id: &str, suffix: &str, maximum: usize, alive: &dyn Fn(u64, u64) -> bool) -> BTreeMap<u64, u64> {
    let mut found = BTreeMap::new();
    let prefix = format!("{id}{suffix}");
    let Ok(entries) = fs::read_dir(grants) else { return found };
    for entry in entries.flatten().filter(|entry| entry.file_name().to_str().is_some_and(|name| name.starts_with(&prefix) && !name.ends_with(".tmp"))).take(maximum) {
        let Some(pid) = entry.file_name().to_str().and_then(|name| name[prefix.len()..].parse::<u64>().ok()).filter(|pid| *pid > 0) else { continue };
        if !entry.metadata().is_ok_and(|metadata| metadata.len() <= MAXIMUM_MARKER_BYTES) { continue; }
        let Some(row) = fs::read(entry.path()).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()) else { continue };
        if let (Some(since), Some(start)) = (row["since"].as_u64(), row["startMs"].as_u64()) {
            if alive(pid, start) { found.insert(pid, since); }
        }
    }
    found
}

/// 🛌️ Since when the whole tree below `holder` waits under the grant `id`; the process table is read only when a marker exists.
pub fn tree_since(grants: &Path, id: &str, holder: u64, suffix: &str, maximum: usize, alive: &dyn Fn(u64, u64) -> bool, table: &dyn Fn() -> Option<Children>) -> u64 {
    let marked = markers(grants, id, suffix, maximum, alive);
    if marked.is_empty() { return 0; }
    table().map_or(0, |children| tree_waits(&children, holder, &marked))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fixture() -> Value { serde_json::from_str(include_str!("../../🧪️tests/🫳️holder-lend/🧫️fixtures/🔣️.json")).expect("holder lending vectors") }

    #[test]
    fn rule_equals_the_python_oracle_on_every_stored_fact_table() {
        let fixture = fixture();
        let rows = fixture["rules"].as_array().unwrap();
        let (mut lend, mut resume) = (0, 0);
        for row in rows {
            let facts = &row["facts"];
            let number = |name: &str| facts[name].as_u64().unwrap();
            let flag = |name: &str| facts[name].as_bool().unwrap();
            let verdict = action(&Facts { lent: flag("lent"), retained: flag("retained"), own: number("own"), tree_since: number("treeSince"), at: number("at"), since_ms: number("sinceMs"), lend_after_ms: number("lendAfterMs"), rebuild_booked: flag("rebuildBooked") }, || flag("childless"));
            let expected = match row["expect"].as_str().unwrap() { "lend" => Action::Lend, "resume" => Action::Resume, _ => Action::Keep };
            assert_eq!(verdict, expected, "{facts}");
            if verdict == Action::Lend { lend += 1; }
            if verdict == Action::Resume { resume += 1; }
        }
        assert!(lend > 10 && resume > 10);
    }

    #[test]
    fn tree_walk_equals_the_python_oracle_on_every_stored_tree() {
        let fixture = fixture();
        let trees = fixture["trees"].as_array().unwrap();
        let pairs = |value: &Value| -> BTreeMap<u64, u64> { value.as_object().unwrap().iter().map(|(pid, since)| (pid.parse().unwrap(), since.as_u64().unwrap())).collect() };
        let mut waiting = 0;
        for tree in trees {
            let children: Children = tree["children"].as_object().unwrap().iter().map(|(pid, kids)| (pid.parse().unwrap(), kids.as_array().unwrap().iter().map(|kid| kid.as_u64().unwrap()).collect())).collect();
            let found = tree_waits(&children, tree["root"].as_u64().unwrap(), &pairs(&tree["markers"]));
            assert_eq!(found, tree["expect"].as_u64().unwrap(), "{}", tree["name"]);
            if found > 0 { waiting += 1; }
        }
        assert!(waiting > 50);
    }

    #[test]
    fn the_children_are_asked_only_when_the_rule_needs_them() {
        let retained = Facts { lent: false, retained: true, own: 50_000, tree_since: 0, at: 100_000, since_ms: 60_000, lend_after_ms: 30_000, rebuild_booked: false };
        assert_eq!(action(&retained, || panic!("a retained holder never lists its children")), Action::Keep);
        let lent = Facts { lent: true, ..retained };
        assert_eq!(action(&lent, || panic!("a retained holder never lists its children")), Action::Resume);
    }

    #[test]
    fn markers_of_a_dead_or_reused_process_never_count_and_the_table_is_read_only_for_a_marker() {
        let directory = std::env::temp_dir().join(format!("semio-holder-lend-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("grant0000001.wait.200"), json!({"since": 70, "start": "x", "startMs": 5}).to_string()).unwrap();
        fs::write(directory.join("grant0000001.wait.201"), json!({"since": 80, "start": "x", "startMs": 6}).to_string()).unwrap();
        fs::write(directory.join("grant0000001.wait.202.tmp"), "{}").unwrap();
        fs::write(directory.join("grant0000001.wait.203"), "not json").unwrap();
        fs::write(directory.join("grant0000002.wait.200"), json!({"since": 1, "startMs": 5}).to_string()).unwrap();
        let alive = |pid: u64, start: u64| pid == 200 && start == 5;
        let table = || Some(Children::from([(100, vec![200])]));
        assert_eq!(markers(&directory, "grant0000001", ".wait.", 64, &alive), BTreeMap::from([(200, 70)]));
        assert_eq!(tree_since(&directory, "grant0000001", 100, ".wait.", 64, &alive, &table), 70);
        assert_eq!(tree_since(&directory, "grant0000001", 100, ".wait.", 64, &|_, _| false, &|| panic!("no marker, no table")), 0);
        assert_eq!(tree_since(&directory, "grant0000001", 100, ".wait.", 64, &alive, &|| None), 0);
        fs::remove_dir_all(&directory).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_live_process_table_lists_the_real_children_of_the_caller_and_not_its_own_listing_process() {
        let mut child = std::process::Command::new("/bin/sleep").arg("30").spawn().unwrap();
        let table = children_table().expect("process table");
        let me = u64::from(std::process::id());
        let kids = table.get(&me).cloned().unwrap_or_default();
        assert!(kids.contains(&u64::from(child.id())));
        for kid in kids {
            let command = std::process::Command::new("ps").args(["-o", "command=", "-p", &kid.to_string()]).output().unwrap();
            assert!(!String::from_utf8_lossy(&command.stdout).contains("ps -axo"), "child {kid} is the listing process");
        }
        child.kill().unwrap();
        child.wait().unwrap();
    }
}
