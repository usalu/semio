//! 🔒️ Leases: holders, waiters and cycles of the checkout's lease directory, with the history of the kinds of hold the waiters queue behind.
//!
//! @see ../🟦️.ts `readFleetLeasesV1`

use super::Context;
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::n;
use serde_json::Value;

const DIRECTORY: [&str; 5] = [".cache", "b", "l", "m", "data"];
const STANDING: [&str; 13] = ["state", "priority", "phase", "done", "total", "etaMinutes", "etaOverdue", "implementationDigest", "implementationAgeSeconds", "parentPid", "chain", "silentSeconds", "staleIds"];

fn picked(row: &Value, keys: &[&str]) -> Vec<(String, Json)> {
    keys.iter().filter_map(|key| row.get(*key).filter(|value| !value.is_null()).map(|value| ((*key).to_owned(), Json::from_value(value)))).collect()
}

fn standing(row: &Value) -> Json {
    let mut fields = picked(row, &STANDING);
    fields.retain(|(key, value)| key != "etaOverdue" || matches!(value, Json::Bool(true)));
    Json::Obj(fields)
}

fn history_key(resource: &str, command: &str) -> String {
    let family: String = resource.split(':').next().unwrap_or_default().chars().take(48).collect();
    let words = command.split_whitespace().filter(|word| !word.starts_with(['-', '/', '@', '.']) && ![".ts", ".mjs", ".js"].iter().any(|ending| word.ends_with(ending))).take(2).collect::<Vec<_>>().join(" ");
    format!("{family} {words}").trim().to_owned()
}

fn holder(row: &Value) -> Json {
    let mut fields = picked(row, &["pid", "resource", "mode", "class", "heldSeconds", "command", "session", "agent"]);
    if row.get("standing").is_some_and(Value::is_object) { fields.push(("standing".to_owned(), standing(&row["standing"]))); }
    Json::Obj(fields)
}

fn waiter(row: &Value) -> Json {
    let mut fields = picked(row, &["pid", "resource", "mode", "class", "waitedSeconds", "blockers", "position", "command", "session", "agent", "priority"]);
    fields.push(("historyKey".to_owned(), Json::from(history_key(row["resource"].as_str().unwrap_or_default(), row["command"].as_str().unwrap_or_default()))));
    Json::Obj(fields)
}

/// 🔒️ The holders, waiters and cycles of the lease registry of this checkout and the history of the waited kinds of hold.
pub fn read(ctx: &Context) -> Result<Json, String> {
    let env = |name: &str| ctx.env(name);
    let directory = machine_state::path(&ctx.root, DIRECTORY, &env);
    let directory = std::path::absolute(&directory).unwrap_or(directory).to_string_lossy().into_owned();
    let registry = crate::lease_status::snapshot::registry_root(&env);
    let cancelled = || ctx.cancelled() || ctx.remaining().is_zero();
    let timeout = || if ctx.cancelled() || ctx.remaining().is_zero() { ctx.timeout() } else { "lease registry unreadable".to_owned() };
    let snapshot = crate::lease_status::snapshot::read(&registry, &directory, &env, ctx.now, 0, &cancelled).ok_or_else(timeout)?;
    let report = crate::lease_status::report(&snapshot, &crate::lease_status::POLICY, &cancelled).ok_or_else(timeout)?;
    let rows = |key: &str| report[key].as_array().map(Vec::as_slice).unwrap_or_default();
    let (holders, waiters): (Vec<Json>, Vec<Json>) = (rows("holders").iter().map(holder).collect(), rows("waiters").iter().map(waiter).collect());
    let cycles = rows("cycles").iter().map(|cycle| Json::from(cycle["members"].as_array().map(|members| members.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" → ")).unwrap_or_default())).collect();
    let mut history = Json::obj();
    for row in &waiters {
        let key = row.get("historyKey").and_then(Json::as_str).unwrap_or_default();
        if history.get(key).is_none() { history.set(key, Json::Arr(snapshot.history.get(key).map(|samples| samples.iter().map(|sample| n(*sample)).collect()).unwrap_or_default())); }
    }
    Ok(Json::obj().with("leases", Json::obj().with("holders", Json::Arr(holders)).with("waiters", Json::Arr(waiters)).with("cycles", Json::Arr(cycles))).with("history", history))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_history_key_names_the_family_and_the_first_two_plain_words() {
        assert_eq!(history_key("native-fixed-image:/x/y", "abc service host run"), "native-fixed-image abc service");
        assert_eq!(history_key("a:b", "--flag ./x.ts run"), "a run");
        assert_eq!(history_key("a:b", ""), "a");
    }

    #[test]
    fn a_standing_keeps_the_order_of_the_twin_and_drops_a_false_overdue() {
        let row = serde_json::json!({"silentSeconds": 3, "state": "silent", "etaOverdue": false, "chain": [1, 2], "priority": "agent", "implementationDigest": "d"});
        assert_eq!(standing(&row).compact(), r#"{"state":"silent","priority":"agent","implementationDigest":"d","chain":[1,2],"silentSeconds":3}"#);
    }

    #[test]
    #[ignore = "reads the live machine; compared with the TypeScript twin by the ticket oracle script"]
    fn live_facts_are_written_for_the_oracle_comparison() {
        let (Ok(out), Ok(now)) = (std::env::var("ORACLE_OUT"), std::env::var("ORACLE_NOW")) else { return };
        let base = super::super::Base { root: std::env::var("ORACLE_ROOT").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::current_dir().expect("directory")), language: "en".into(), now: now.parse().expect("now"), origin: None, worker_origin: None, environment: std::sync::Arc::new(std::env::vars().collect()), cancelled: Default::default() };
        for id in ["leases", "capacity", "scheduler"] {
            let facts = super::super::collect(&base, Some(&[id]), false, std::time::Duration::from_secs(5));
            let source = facts.get("sources").map(|rows| rows.compact()).unwrap_or_default();
            let body: Vec<(String, Json)> = facts.entries().iter().filter(|(key, _)| !["version", "atMs", "workspace", "sources"].contains(&key.as_str())).cloned().collect();
            std::fs::write(format!("{out}/{id}.json"), Json::Obj(body).pretty() + "\n").expect("write facts");
            std::fs::write(format!("{out}/{id}.source"), source).expect("write source");
        }
    }
}
