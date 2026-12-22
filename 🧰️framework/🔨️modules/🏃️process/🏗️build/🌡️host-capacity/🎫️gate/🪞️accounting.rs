//! 🪞️ Account an adopted process once when its exact owner also holds an explicit grant.

use serde_json::Value;
use std::collections::{HashMap, HashSet};

fn owner(row: &Value) -> Option<(u64, u64, u64)> {
    let boot = row.get("bootAtMs")?.as_u64().filter(|value| *value > 0)?;
    let pid = row.get("pid")?.as_u64().filter(|value| *value > 0)?;
    let start = row.get("startMs")?.as_u64().filter(|value| *value > 0)?;
    Some((boot, pid, start))
}

/// 🧮️ Keeps every physical row except an adopted charge covered by the same positively observed explicit owner.
pub fn retain_charged(rows: &mut Vec<Value>, mut live: impl FnMut(u64, u64, u64) -> bool) {
    let explicit: HashSet<_> = rows.iter().filter(|row| row["operation"] != "unadmitted-run" && row.get("lentSinceMs").is_none() && row.get("foreign").is_none()).filter_map(owner).filter(|&(boot, pid, start)| live(boot, pid, start)).collect();
    let mut largest: HashMap<(u64,u64,u64), (u64,String)> = HashMap::new();
    for row in rows.iter() {
        if row["operation"] != "unadmitted-run" || row.get("foreign").is_some() || row["priority"] != "lent" || row["retainReservation"] != true || row.get("lentSinceMs").is_some() { continue; }
        if let Some(key) = owner(row).filter(|&(boot,pid,start)| live(boot,pid,start)) {
            let charge = row["reservedMegabytes"].as_u64().unwrap_or(0);
            let id = row["id"].as_str().unwrap_or_default();
            if largest.get(&key).is_none_or(|(prior,_)| charge > *prior) { largest.insert(key,(charge,id.to_owned())); }
        }
    }
    rows.retain(|row| {
        if row["operation"] == "unadmitted-run" && row.get("foreign").is_none() && row["priority"] == "lent" && row["retainReservation"] == true && row.get("lentSinceMs").is_none() {
            if let Some(key) = owner(row) { if let Some((_,id)) = largest.get(&key) { return !explicit.contains(&key) && row["id"] == *id; } }
        }
        row["operation"] != "unadmitted-run" || row.get("foreign").is_some() || row.get("lentSinceMs").is_some() || owner(row).is_none_or(|key| !explicit.contains(&key))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_owner_vectors_preserve_unproven_charges() {
        let cases: Value = serde_json::from_str(include_str!("🧪️tests/accounted-grants.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let mut rows = case["grants"].as_array().unwrap().clone();
            let start = case.get("observedStart").map(Value::as_u64).unwrap_or(Some(50));
            retain_charged(&mut rows, |_, _, recorded| start == Some(recorded));
            let actual: Vec<_> = rows.iter().map(|row| row["id"].as_str().unwrap()).collect();
            let expected: Vec<_> = case["expected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect();
            assert_eq!(actual, expected, "{}", case["id"]);
        }
    }
}
