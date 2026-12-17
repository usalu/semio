//! 🪞️ Account an adopted process once when its exact owner also holds an explicit grant.

use serde_json::Value;
use std::collections::HashSet;

fn owner(row: &Value) -> Option<(u64, u64, u64)> {
    let boot = row.get("bootAtMs")?.as_u64()?;
    let pid = row.get("pid")?.as_u64().filter(|value| *value > 0)?;
    let start = row.get("startMs")?.as_u64().filter(|value| *value > 0)?;
    Some((boot, pid, start))
}

/// 🧮️ Keeps every physical row except an adopted charge covered by the same live explicit owner.
pub fn retain_charged(rows: &mut Vec<Value>) {
    let explicit: HashSet<_> = rows.iter().filter(|row| row["operation"] != "unadmitted-run" && row.get("lentSinceMs").is_none() && row.get("foreign").is_none()).filter_map(owner).collect();
    rows.retain(|row| row["operation"] != "unadmitted-run" || row.get("foreign").is_some() || owner(row).is_none_or(|key| !explicit.contains(&key)));
}
