//! 🏗️ Bazel: every slot with an output base, the server process living in it and its memory, and what the slot remembers.
//!
//! @see ../🟦️.ts `readFleetBazelV1`, ../../../🔧️tools/🏗️bazel/🧵️sessions/📖️status/🟦️.ts

use super::Context;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::Q;
use semio_framework_repo_fleet_status::obj;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::LazyLock;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../../🔧️tools/🏗️bazel/🧵️sessions/🧬️schema/🔣️.json")).expect("bazel sessions schema")["definitions"]["Policy"]["const"].clone());

fn slot_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    (2..=3).contains(&bytes.len()) && matches!(bytes[0], b's' | b'd') && bytes[1..].iter().all(u8::is_ascii_digit)
}

fn hex(text: &str, length: usize) -> bool { text.len() == length && text.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) }

fn session(text: &str) -> bool {
    let Some((first, second)) = text.split_once('.') else { return false };
    let mut tail = second.bytes();
    hex(first, 12) && tail.next().is_some_and(|byte| byte.is_ascii_lowercase()) && second.len() <= 12 && tail.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}

fn agent(text: &str) -> bool { (1..=64).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-')) }

/// 🏗️ The slots that have an output base, in directory order.
pub fn slots(server: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(server).into_iter().flatten().filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir())).filter_map(|entry| entry.file_name().into_string().ok()).filter(|name| slot_name(name)).collect();
    names.sort();
    names
}

/// 🔎️ The pid of the server living in an output base: its pid file names a process that still exists.
pub fn server_pid(output_base: &Path) -> Option<u64> {
    let file = POLICY["stop"]["pidFile"].as_str()?;
    let pid: u64 = std::fs::read_to_string(output_base.join(file)).ok()?.trim().parse().ok()?;
    (pid > 0 && pid <= 9_007_199_254_740_991 && semio_framework_agent_sessions::alive(pid)).then_some(pid)
}

/// 🧠️ What a slot remembers, or `None` when it remembers nothing valid.
pub fn slot_state(server: &Path, slot: &str) -> Option<Json> {
    let suffix = POLICY["names"]["stateSuffix"].as_str()?;
    let value = Json::parse(&std::fs::read_to_string(server.join(format!("{slot}{suffix}"))).ok()?)?;
    let allowed = ["version", "slot", "key", "keys", "usedAt", "session", "agent"];
    let closed = value.entries().iter().all(|(key, _)| allowed.contains(&key.as_str())) && allowed[..5].iter().all(|key| value.is_defined(key));
    let keys = value.at("keys").list();
    let valid = closed && value.at("version").num() == 1.0 && value.at("slot").text() == slot && hex(value.at("key").text(), 16) && matches!(value.at("keys"), Json::Arr(_)) && keys.len() <= 64
        && keys.iter().all(|key| hex(key.text(), 16)) && value.at("usedAt").is_number() && value.at("usedAt").num() >= 0.0 && value.at("usedAt").num().fract() == 0.0
        && (!value.is_defined("session") || session(value.at("session").text())) && (!value.is_defined("agent") || agent(value.at("agent").text()));
    valid.then_some(value)
}

#[cfg(unix)]
fn tree_megabytes(pids: &[u64]) -> BTreeMap<u64, Option<u64>> {
    let listing = std::process::Command::new("ps").args(["-axo", "pid=,ppid=,rss="]).output().ok().filter(|run| run.status.success()).map(|run| String::from_utf8_lossy(&run.stdout).into_owned()).unwrap_or_default();
    let mut rows: BTreeMap<u64, (u64, u64)> = BTreeMap::new();
    for line in listing.lines() {
        let mut columns = line.split_whitespace().map(|word| word.parse::<u64>());
        if let (Some(Ok(pid)), Some(Ok(parent)), Some(Ok(rss))) = (columns.next(), columns.next(), columns.next()) { rows.insert(pid, (parent, rss)); }
    }
    pids.iter().map(|root| {
        let Some(own) = rows.get(root) else { return (*root, None) };
        let (mut total, mut work, mut seen) = (own.1, vec![*root], std::collections::BTreeSet::from([*root]));
        while let Some(pid) = work.pop() {
            for (child, (parent, rss)) in &rows { if *parent == pid && seen.insert(*child) { total += rss; work.push(*child); } }
        }
        (*root, Some(total / 1024))
    }).collect()
}

#[cfg(not(unix))]
fn tree_megabytes(pids: &[u64]) -> BTreeMap<u64, Option<u64>> { pids.iter().map(|pid| (*pid, None)).collect() }

/// 🏗️ The bazel fact of the slots below a server directory.
pub fn read_slots(server: &Path) -> Json {
    let names = slots(server);
    let pids: Vec<Option<u64>> = names.iter().map(|slot| server_pid(&server.join(slot))).collect();
    let trees = tree_megabytes(&pids.iter().flatten().copied().collect::<Vec<_>>());
    let rows = names.iter().zip(&pids).map(|(slot, pid)| {
        let mut row = obj! {"slot" => slot.as_str(), "pid" => pid.map_or(Json::Null, Json::from), "treeMegabytes" => pid.and_then(|pid| trees.get(&pid).copied().flatten()).map_or(Json::Null, Json::from)};
        if let Some(state) = slot_state(server, slot) {
            for key in ["key", "usedAt", "session", "agent"] { if state.is_defined(key) { row.set(key, state.at(key).clone()); } }
        }
        row
    }).collect();
    obj! {"bazel" => obj! {"slotPrefix" => POLICY["leases"]["slotPrefix"].as_str().unwrap_or_default(), "slots" => Json::Arr(rows)}}
}

/// 🏗️ Reads the Bazel slots of the products partition of this checkout.
pub fn read(ctx: &Context) -> Result<Json, String> {
    let env = |name: &str| ctx.env(name);
    let server = machine_state::path(&ctx.root, [".cache", "b", "p", "m", "bazel", "outputs", "server"], &env);
    Ok(read_slots(&server))
}
