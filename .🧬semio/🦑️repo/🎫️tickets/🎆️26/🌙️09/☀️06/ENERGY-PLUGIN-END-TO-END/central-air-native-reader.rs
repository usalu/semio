//! 🌬️ Strict foreign-object reader for one bounded central-air graph.

use super::*;
use super::air_native_commit::StagedAirImport;
use super::air_native_materialize::Candidate;
use std::collections::{BTreeMap, BTreeSet};

const KINDS: [&str; 17] = ["AirLoopHVAC", "BranchList", "Branch", "Fan:ConstantVolume", "Coil:Heating:Electric", "SetpointManager:Scheduled", "SetpointManager:MixedAir", "AirLoopHVAC:SupplyPath", "AirLoopHVAC:ZoneSplitter", "AirLoopHVAC:ReturnPath", "AirLoopHVAC:ZoneMixer", "AirTerminal:SingleDuct:ConstantVolume:NoReheat", "ZoneHVAC:AirDistributionUnit", "ZoneHVAC:EquipmentConnections", "ZoneHVAC:EquipmentList", "AvailabilityManager:Scheduled", "AvailabilityManagerAssignmentList"];
const LITERALS: [&str; 9] = ["Temperature", "Coil:Heating:Electric", "Fan:ConstantVolume", "AirLoopHVAC:ZoneSplitter", "AirLoopHVAC:ZoneMixer", "AirTerminal:SingleDuct:ConstantVolume:NoReheat", "ZoneHVAC:AirDistributionUnit", "AvailabilityManager:Scheduled", "SequentialLoad"];
const NODE_ROLES: [&str; 9] = ["central supply inlet", "central coil outlet", "central fan outlet", "central demand inlet", "central terminal inlet", "central zone inlet", "central zone air", "central zone return", "central demand outlet"];

#[derive(Default)]
struct Bindings {
    forward: BTreeMap<String, String>,
    reverse: BTreeMap<String, String>,
    numbers: BTreeMap<String, f64>,
}

impl Bindings {
    fn name(&mut self, reference: &str, actual: &str) -> Result<(), &'static str> {
        if reference.is_empty() || actual.is_empty() || !reference.is_ascii() || !actual.is_ascii() { return Err("central-air.name"); }
        let reference = reference.to_ascii_lowercase();
        let actual = actual.to_ascii_lowercase();
        if self.forward.get(&reference).is_some_and(|value| value != &actual) || self.reverse.get(&actual).is_some_and(|value| value != &reference) { return Err("central-air.identity"); }
        self.forward.insert(reference.clone(), actual.clone());
        self.reverse.insert(actual, reference);
        Ok(())
    }
    fn bound(&self, name: &str) -> Result<&str, &'static str> {
        self.forward.get(name).map(String::as_str).ok_or("central-air.reference")
    }
    fn numeric(&self, name: &str) -> Result<f64, &'static str> {
        self.numbers.get(name).copied().ok_or("central-air.number")
    }
}

fn variable(kind: &str, field: &str) -> Option<&'static str> {
    match (kind, field) {
        ("AirLoopHVAC", "design_supply_air_flow_rate") => Some("flow"),
        ("Fan:ConstantVolume", "maximum_flow_rate") => Some("fan_flow"),
        ("Fan:ConstantVolume", "pressure_rise") => Some("pressure"),
        ("Fan:ConstantVolume", "fan_total_efficiency") => Some("fan_efficiency"),
        ("Coil:Heating:Electric", "nominal_capacity") => Some("capacity"),
        ("Coil:Heating:Electric", "efficiency") => Some("coil_efficiency"),
        ("AirTerminal:SingleDuct:ConstantVolume:NoReheat", "maximum_air_flow_rate") => Some("terminal_flow"),
        _ => None,
    }
}

fn matches_template(expected: &Value, actual: &Value, kind: &str, field: &str, bindings: &mut Bindings) -> Result<(), &'static str> {
    if let Some(key) = variable(kind, field) {
        let value = actual.as_f64().filter(|value| value.is_finite()).ok_or("central-air.number")?;
        bindings.numbers.insert(key.to_string(), value);
        return Ok(());
    }
    match (expected, actual) {
        (Value::Object(reference), Value::Object(object)) => match_fields(reference, object, kind, bindings)?,
        (Value::Array(reference), Value::Array(array)) => {
            if reference.len() != array.len() { return Err("central-air.cardinality"); }
            for (left, right) in reference.iter().zip(array) { matches_template(left, right, kind, field, bindings)?; }
        }
        (Value::String(reference), Value::String(value)) => {
            if LITERALS.iter().any(|literal| *literal == reference.as_str()) {
                if !reference.eq_ignore_ascii_case(value) { return Err("central-air.kind"); }
            } else { bindings.name(reference, value)?; }
        }
        (Value::Number(_), Value::Number(_)) => {
            if expected.as_f64() != actual.as_f64() || actual.as_f64().is_none_or(|value| !value.is_finite()) { return Err("central-air.number"); }
        }
        _ if expected == actual => {}
        _ => return Err("central-air.value"),
    }
    Ok(())
}

fn match_fields(reference: &Object, object: &Object, kind: &str, bindings: &mut Bindings) -> Result<(), &'static str> {
    if reference.len() != object.len() { return Err("central-air.fields"); }
    for (key, value) in reference.iter() {
        matches_template(value, object.get(key).ok_or("central-air.fields")?, kind, key, bindings)?;
    }
    Ok(())
}

fn singleton<'a>(root: &'a Object, kind: &str) -> Result<(&'a str, &'a Object), &'static str> {
    let group = root.get(kind).and_then(Value::as_object).ok_or("central-air.missing")?;
    if group.len() != 1 { return Err("central-air.cardinality"); }
    let (name, value) = group.member_at(0).ok_or("central-air.missing")?;
    Ok((name, value.as_object().ok_or("central-air.object")?))
}

fn named<'a>(root: &'a Object, kind: &str, name: &str) -> Result<&'a Object, &'static str> {
    let group = root.get(kind).and_then(Value::as_object).ok_or("central-air.missing")?;
    let mut matching = group.iter().filter(|(candidate, _)| candidate.eq_ignore_ascii_case(name));
    let (_, value) = matching.next().ok_or("central-air.reference")?;
    if matching.next().is_some() { return Err("central-air.ambiguous"); }
    value.as_object().ok_or("central-air.object")
}

fn schedule_census(root: &Object) -> Result<(), &'static str> {
    let mut names = BTreeSet::new();
    let mut ids = BTreeSet::new();
    for (kind, group) in root.iter() {
        if !kind.to_ascii_lowercase().starts_with("schedule:") { continue; }
        for (name, _) in group.as_object().ok_or("central-air.object")?.iter() {
            if !name.is_ascii() || !names.insert(name.to_ascii_lowercase()) { return Err("central-air.ambiguous"); }
            if let Some((head, raw)) = name.split_once(' ') {
                if head.eq_ignore_ascii_case("schedule") {
                    if raw.is_empty() || !raw.bytes().all(|byte| byte.is_ascii_digit()) { return Err("central-air.schedule"); }
                    let id = raw.parse::<u32>().map_err(|_| "central-air.schedule")?;
                    if !ids.insert(id) { return Err("central-air.ambiguous"); }
                }
            }
        }
    }
    Ok(())
}

fn external_node_reference(value: &Value, nodes: &BTreeSet<String>) -> bool {
    match value {
        Value::String(name) => nodes.contains(&name.to_ascii_lowercase()),
        Value::Array(values) => values.iter().any(|value| external_node_reference(value, nodes)),
        Value::Object(object) => object.iter().any(|(_, value)| external_node_reference(value, nodes)),
        _ => false,
    }
}

fn constant<'a>(root: &'a Object, name: &str, expected: Option<f64>) -> Result<&'a Object, &'static str> {
    let fields = named(root, "Schedule:Constant", name)?;
    if fields.len() != 2 || !fields.contains_key("schedule_type_limits_name") || !fields.contains_key("hourly_value") { return Err("central-air.schedule"); }
    let value = number(fields, "hourly_value").filter(|value| value.is_finite()).ok_or("central-air.schedule")?;
    if expected.is_some_and(|expected| value != expected) { return Err("central-air.schedule"); }
    Ok(fields)
}

/// 🔎️ Stages a strict graph only after checking all owned records and native references.
pub(super) fn stage(root: &Object, schedules: &ScheduleNames) -> Result<StagedAirImport, &'static str> {
    for (kind, group) in root.iter() {
        let lower = kind.to_ascii_lowercase();
        if ["airloophvac", "zonehvac:", "airterminal:", "fan:", "coil:", "availabilitymanager", "setpointmanager:", "branch", "connector", "nodelist", "outdoorair:"].iter().any(|prefix| lower.starts_with(*prefix)) && !KINDS.contains(&kind) && group.as_object().is_none_or(|rows| !rows.is_empty()) { return Err("central-air.unsupported"); }
    }
    schedule_census(root)?;
    let template = semio_framework_pack_json::parse(include_str!("🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| "central-air.template")?;
    let template = template.as_object().ok_or("central-air.template")?;
    let mut bindings = Bindings::default();
    let mut records = Vec::new();
    for kind in KINDS {
        let (reference_name, reference) = singleton(template, kind)?;
        let (name, fields) = singleton(root, kind)?;
        bindings.name(reference_name, name)?;
        match_fields(reference, fields, kind, &mut bindings)?;
        records.push((kind.to_string(), name.to_string()));
    }
    let (zone_name, zone) = singleton(root, "Zone")?;
    bindings.name("ZONE ONE", zone_name)?;
    if zone.get("multiplier").is_some_and(|value| value.as_f64() != Some(1.0)) { return Err("central-air.zone"); }
    let run_name = bindings.bound("central run switch")?;
    let always_name = bindings.bound("central always on")?;
    let temperature_name = bindings.bound("central supply temperature")?;
    let run = constant(root, run_name, Some(1.0))?;
    let always = constant(root, always_name, Some(1.0))?;
    let temperature = constant(root, temperature_name, None)?;
    let run_limits = text(run, "schedule_type_limits_name").ok_or("central-air.schedule")?;
    let any_limits = named(root, "ScheduleTypeLimits", run_limits)?;
    let unbounded = any_limits.is_empty() || (any_limits.len() == 2
        && text(any_limits, "numeric_type").is_some_and(|value| value.eq_ignore_ascii_case("Continuous"))
        && text(any_limits, "unit_type").is_some_and(|value| value.eq_ignore_ascii_case("Dimensionless")));
    if !text(always, "schedule_type_limits_name").is_some_and(|name| name.eq_ignore_ascii_case(run_limits)) || !unbounded { return Err("central-air.schedule"); }
    let limits = named(root, "ScheduleTypeLimits", text(temperature, "schedule_type_limits_name").ok_or("central-air.schedule")?)?;
    if limits.len() != 4 || !text(limits, "numeric_type").is_some_and(|value| value.eq_ignore_ascii_case("Continuous")) || !text(limits, "unit_type").is_some_and(|value| value.eq_ignore_ascii_case("Temperature")) { return Err("central-air.schedule"); }
    let get = |fields: &Object, field: &str| number(fields, field).filter(|value| value.is_finite()).ok_or("central-air.number");
    let (minimum_c, maximum_c, setpoint_c) = (get(limits, "lower_limit_value")?, get(limits, "upper_limit_value")?, get(temperature, "hourly_value")?);
    let schedule = |name: &str| -> Result<ScheduleId, &'static str> {
        let id = schedule_id_from_name(name).ok_or("central-air.schedule")?;
        if schedules.find(name) != Some(id) { return Err("central-air.schedule"); }
        Ok(id)
    };
    let (availability_id, setpoint_id, always_id) = (schedule(run_name)?, schedule(temperature_name)?, schedule(always_name)?);
    let flow = bindings.numeric("flow")?;
    if flow != bindings.numeric("fan_flow")? || flow != bindings.numeric("terminal_flow")? { return Err("central-air.flow"); }
    let nodes: BTreeSet<String> = NODE_ROLES.iter().map(|name| bindings.bound(name).map(str::to_string)).collect::<Result<_, _>>()?;
    for (kind, group) in root.iter() {
        if kind.starts_with("Output:") { continue; }
        if let Some(group) = group.as_object() {
            for (name, fields) in group.iter() {
                if records.iter().any(|(owned_kind, owned_name)| owned_kind.as_str() == kind && owned_name.as_str() == name) { continue; }
                if external_node_reference(fields, &nodes) { return Err("central-air.external-node"); }
            }
        }
    }
    let (loop_name, _) = singleton(root, "AirLoopHVAC")?;
    let (_, equipment) = singleton(root, "ZoneHVAC:EquipmentList")?;
    let adu_reference = equipment.get("equipment").and_then(Value::as_array).and_then(|items| items.first()).and_then(Value::as_object).and_then(|item| text(item, "zone_equipment_name")).ok_or("central-air.reference")?.to_string();
    let candidate = Candidate { name: loop_name.to_string(), zone_id: EntityId(1), availability_id, setpoint_id, always_id,
        flow_m3_s: flow, fan_pressure_pa: bindings.numeric("pressure")?, fan_efficiency: bindings.numeric("fan_efficiency")?,
        heating_capacity_w: bindings.numeric("capacity")?, heating_efficiency: bindings.numeric("coil_efficiency")?, minimum_c, maximum_c, setpoint_c };
    Ok(StagedAirImport { candidate, records, adu_reference })
}
