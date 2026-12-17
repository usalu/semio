//! 🛡️ The Rust twin of `./🟦️.ts`: the pure decisions of the drain rule (a promotion only moves the pointer, a run keeps its generation, a superseded service ends only without a client and a plan in flight, a run ends only its own process tree, a younger generation never ends a busy predecessor, `stop` is the only signal to a service).
//! See `./🧬️schema/🔣️.json` and the shared vectors `./🧪️tests/🧫️fixtures/🔣️.json`.

use std::collections::{BTreeMap, BTreeSet, HashSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Service {
    pub generation: String,
    pub clients: u64,
    pub in_flight: u64,
    pub stalled_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Retain,
    Drain,
    Stop,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub generation: String,
    pub action: Action,
    pub reason: &'static str,
    pub stuck: bool,
}

/// 🚰️ What happens to each service generation when `wanted` is promoted: only a superseded service without a client and without a plan in flight stops; the clock only flags `stuck`.
pub fn drain_verdict(wanted: &str, services: &[Service], stall_ms: u64) -> Vec<Verdict> {
    let mut rows: Vec<&Service> = services.iter().collect();
    rows.sort_by(|left, right| left.generation.cmp(&right.generation));
    rows.into_iter()
        .map(|service| {
            let busy = service.clients > 0 || service.in_flight > 0;
            if service.generation == wanted {
                return Verdict { generation: service.generation.clone(), action: Action::Retain, reason: "wanted", stuck: false };
            }
            let reason = if service.in_flight > 0 { "in-flight" } else if service.clients > 0 { "clients" } else { "unused" };
            Verdict { generation: service.generation.clone(), action: if busy { Action::Drain } else { Action::Stop }, reason, stuck: busy && service.stalled_ms >= stall_ms }
        })
        .collect()
}

/// 📌️ The generation of a run: the one it has, else the one `current` answers (read at most once).
pub fn run_generation(started: Option<&str>, current: impl FnOnce() -> String) -> String {
    started.map(str::to_owned).unwrap_or_else(current)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Run,
    Service,
    Tool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Process {
    pub pid: u32,
    pub ppid: u32,
    pub owner: Option<String>,
    pub kind: Kind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillScope {
    pub pids: Vec<u32>,
    pub unknown: bool,
}

/// 🎯️ The root and every descendant that carries the run's tag and is not a service (a service and everything below it is out of scope); an unreadable table is an unknown scope with only the root. Leaves first.
pub fn kill_scope(run_id: &str, root_pid: u32, table: Option<&[Process]>) -> KillScope {
    let rows = match table {
        Some(rows) if !rows.is_empty() => rows,
        _ => return KillScope { pids: vec![root_pid], unknown: true },
    };
    let mut children: BTreeMap<u32, Vec<&Process>> = BTreeMap::new();
    for row in rows {
        children.entry(row.ppid).or_default().push(row);
    }
    let mut found = vec![(root_pid, 0usize)];
    let mut seen: HashSet<u32> = HashSet::from([root_pid]);
    let mut stack = vec![(root_pid, 0usize)];
    while let Some((pid, depth)) = stack.pop() {
        for child in children.get(&pid).map(Vec::as_slice).unwrap_or(&[]) {
            if child.kind == Kind::Service || !seen.insert(child.pid) {
                continue;
            }
            if child.owner.as_deref() == Some(run_id) {
                found.push((child.pid, depth + 1));
            }
            stack.push((child.pid, depth + 1));
        }
    }
    found.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
    KillScope { pids: found.into_iter().map(|row| row.0).collect(), unknown: false }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub digest: String,
    pub promoted_at_ms: u64,
    pub unused_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Retention {
    pub keep: Vec<(String, &'static str)>,
    pub remove: Vec<String>,
}

/// 🗃️ Which snapshots a promotion keeps: the current one, every one a run or a client names, the newest `keep_previous` others, and any other not unused for `quiet_ms` yet.
pub fn retained_generations(current: &str, keep_previous: u64, quiet_ms: u64, snapshots: &[Snapshot], runs: &BTreeSet<String>, clients: &BTreeSet<String>) -> Retention {
    let mut rows: Vec<&Snapshot> = snapshots.iter().collect();
    rows.sort_by(|left, right| right.promoted_at_ms.cmp(&left.promoted_at_ms).then(left.digest.cmp(&right.digest)));
    let (mut keep, mut remove, mut previous) = (Vec::new(), Vec::new(), 0u64);
    for row in rows {
        if row.digest == current {
            keep.push((row.digest.clone(), "current"));
        } else if runs.contains(&row.digest) {
            keep.push((row.digest.clone(), "run"));
        } else if clients.contains(&row.digest) {
            keep.push((row.digest.clone(), "client"));
        } else if previous < keep_previous {
            previous += 1;
            keep.push((row.digest.clone(), "previous"));
        } else if row.unused_ms < quiet_ms {
            keep.push((row.digest.clone(), "young"));
        } else {
            remove.push(row.digest.clone());
        }
    }
    keep.sort();
    remove.sort();
    Retention { keep, remove }
}

/// 🛑 Whether `repo service host stop` signals the service: it refuses while clients use it unless forced.
pub fn stop_verdict(clients: &[String], force: bool) -> (bool, Vec<String>) {
    let named: Vec<String> = clients.iter().cloned().collect::<BTreeSet<_>>().into_iter().collect();
    (force || named.is_empty(), named)
}

/// 🥇️ A younger generation waits for a busy or held older one and never ends it; `stuck` only reports.
pub fn predecessor_verdict(busy: u64, clients: u64, progress_age_ms: u64, stale_ms: u64) -> (bool, bool) {
    let held = busy > 0 || clients > 0;
    (held, held && progress_age_ms >= stale_ms)
}

/// 🪦️ Whether the starter of a booting service may end it: only when no other client is attached.
pub fn may_abandon(others: Option<u64>) -> bool {
    others == Some(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn fixture() -> Value {
        serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).expect("fixture parses")
    }
    fn text(value: &Value, key: &str) -> String {
        value[key].as_str().expect(key).to_owned()
    }
    fn number(value: &Value, key: &str) -> u64 {
        value[key].as_u64().expect(key)
    }
    fn action(action: Action) -> &'static str {
        match action {
            Action::Retain => "retain",
            Action::Drain => "drain",
            Action::Stop => "stop",
        }
    }

    #[test]
    fn drain_verdict_follows_the_shared_vectors() {
        for vector in fixture()["drainVerdict"].as_array().unwrap() {
            let services: Vec<Service> = vector["services"].as_array().unwrap().iter().map(|row| Service { generation: text(row, "generation"), clients: number(row, "clients"), in_flight: number(row, "inFlight"), stalled_ms: number(row, "stalledMs") }).collect();
            let got: Vec<Value> = drain_verdict(&text(vector, "wanted"), &services, number(vector, "stallMs")).into_iter().map(|row| serde_json::json!({"generation": row.generation, "action": action(row.action), "reason": row.reason, "stuck": row.stuck})).collect();
            assert_eq!(Value::Array(got), vector["expect"], "{}", vector["name"]);
        }
    }

    #[test]
    fn run_generation_pins_the_first_answer() {
        for vector in fixture()["runGeneration"].as_array().unwrap() {
            let mut reads = 0;
            let started = vector["started"].as_str();
            let got = run_generation(started, || {
                reads += 1;
                text(vector, "current")
            });
            assert_eq!(got, text(vector, "expect"), "{}", vector["name"]);
            assert_eq!(reads, number(vector, "reads"), "{}", vector["name"]);
        }
    }

    #[test]
    fn kill_scope_follows_the_shared_vectors() {
        for vector in fixture()["killScope"].as_array().unwrap() {
            let table: Option<Vec<Process>> = vector["table"].as_array().map(|rows| {
                rows.iter()
                    .map(|row| Process {
                        pid: number(row, "pid") as u32,
                        ppid: number(row, "ppid") as u32,
                        owner: row["owner"].as_str().map(str::to_owned),
                        kind: match row["kind"].as_str().unwrap() {
                            "run" => Kind::Run,
                            "service" => Kind::Service,
                            _ => Kind::Tool,
                        },
                    })
                    .collect()
            });
            let got = kill_scope(&text(vector, "runId"), number(vector, "rootPid") as u32, table.as_deref());
            assert_eq!(serde_json::json!({"pids": got.pids, "unknown": got.unknown}), vector["expect"], "{}", vector["name"]);
        }
    }

    #[test]
    fn retention_follows_the_shared_vectors() {
        for vector in fixture()["retention"].as_array().unwrap() {
            let snapshots: Vec<Snapshot> = vector["snapshots"].as_array().unwrap().iter().map(|row| Snapshot { digest: text(row, "digest"), promoted_at_ms: number(row, "promotedAtMs"), unused_ms: number(row, "unusedMs") }).collect();
            let names = |key: &str| -> BTreeSet<String> { vector[key].as_array().unwrap().iter().map(|row| text(row, "generation")).collect() };
            let got = retained_generations(&text(vector, "current"), number(vector, "keepPrevious"), number(vector, "quietMs"), &snapshots, &names("runs"), &names("clients"));
            let keep: Vec<Value> = got.keep.iter().map(|(digest, reason)| serde_json::json!({"digest": digest, "reason": reason})).collect();
            assert_eq!(serde_json::json!({"keep": keep, "remove": got.remove}), vector["expect"], "{}", vector["name"]);
        }
    }

    #[test]
    fn stop_predecessor_and_abandon_follow_the_shared_vectors() {
        let document = fixture();
        for vector in document["stop"].as_array().unwrap() {
            let clients: Vec<String> = vector["clients"].as_array().unwrap().iter().map(|row| row.as_str().unwrap().to_owned()).collect();
            let (stops, named) = stop_verdict(&clients, vector["force"].as_bool().unwrap());
            assert_eq!(serde_json::json!({"action": if stops { "stop" } else { "refuse" }, "clients": named}), vector["expect"], "{}", vector["name"]);
        }
        for vector in document["predecessor"].as_array().unwrap() {
            let (wait, stuck) = predecessor_verdict(number(vector, "busy"), number(vector, "clients"), number(vector, "progressAgeMs"), number(vector, "staleMs"));
            assert_eq!(serde_json::json!({"action": if wait { "wait" } else { "ignore" }, "stuck": stuck}), vector["expect"], "{}", vector["name"]);
        }
        for vector in document["abandon"].as_array().unwrap() {
            assert_eq!(if may_abandon(vector["others"].as_u64()) { "abandon" } else { "keep" }, vector["expect"].as_str().unwrap(), "{}", vector["name"]);
        }
    }
}
