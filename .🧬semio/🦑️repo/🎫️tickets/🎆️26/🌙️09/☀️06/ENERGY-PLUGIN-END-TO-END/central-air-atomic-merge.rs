//! 🔀 Detached transaction sketch for an already fully admitted CAV graph.

use super::*;

/// 🧾 Records all preflight evidence needed before mutating writer-owned output.
pub struct CavMergeEvidence<'a> {
    pub zone_name: &'a str,
    pub schedule_name: &'a str,
    pub expected_schedule_value: f64,
    pub schedule_exclusive: bool,
    pub node_names_disjoint: bool,
}

/// 🔐 Atomically merges an admitted graph, while the schedule writer remains its sole owner.
pub fn cav_merge_candidate(document: &mut Object, rows: Vec<CavObject>, evidence: &CavMergeEvidence<'_>) -> Result<(), &'static str> {
    if !evidence.schedule_exclusive || !evidence.node_names_disjoint || !evidence.expected_schedule_value.is_finite() { return Err("cav-preflight"); }
    let mut next = document.clone();
    let existing = next.get("Schedule:Constant").and_then(Value::as_object).and_then(|s| s.get(evidence.schedule_name)).and_then(Value::as_object).ok_or("cav-schedule-missing")?;
    if existing.get("hourly_value").and_then(Value::as_f64) != Some(evidence.expected_schedule_value) { return Err("cav-schedule-mismatch"); }
    if let Some(connections) = next.get("ZoneHVAC:EquipmentConnections") {
        let connections = connections.as_object().ok_or("cav-invalid-connections")?;
        if connections.iter().any(|(_,row)| row.get("zone_name").and_then(Value::as_str).is_some_and(|zone| zone.eq_ignore_ascii_case(evidence.zone_name))) { return Err("cav-zone-owned"); }
    }
    let mut schedule_count = 0usize;
    let mut zone_count = 0usize;
    for (kind,name,row) in rows {
        if kind == "ZoneHVAC:EquipmentConnections" {
            if !row.get("zone_name").and_then(Value::as_str).is_some_and(|zone| zone.eq_ignore_ascii_case(evidence.zone_name)) { return Err("cav-zone-mismatch"); }
            zone_count += 1;
        }
        if name.is_empty() || !name.is_ascii() { return Err("cav-name"); }
        if !next.contains_key(kind) { next.insert(kind,Value::Object(Object::new())); }
        let slot = next.get_mut(kind).and_then(Value::as_object_mut).ok_or("cav-object-type")?;
        let same_schedule = kind == "Schedule:Constant" && name == evidence.schedule_name;
        if slot.iter().any(|(key,_)| key.eq_ignore_ascii_case(&name)) && !same_schedule { return Err("cav-name-collision"); }
        if same_schedule {
            schedule_count += 1;
            if row.get("hourly_value").and_then(Value::as_f64) != Some(evidence.expected_schedule_value) { return Err("cav-schedule-mismatch"); }
            slot.insert(name,row);
        } else { slot.insert(name,row); }
    }
    if schedule_count != 1 || zone_count != 1 { return Err("cav-incomplete-graph"); }
    *document = next;
    Ok(())
}
