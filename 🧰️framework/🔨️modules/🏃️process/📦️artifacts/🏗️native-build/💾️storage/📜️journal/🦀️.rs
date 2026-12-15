//! 📜️ The native storage custody journal: the allocation records, the event projection that charges every reservation until physical retirement, and the replacement funding that retains a predecessor while a delta is pending. Pure data and rules, no storage, lease or cleanup authority.
//! @see 🧬️schema/🔣️.json (../🧬️schema/🔣️.json)
//! @see 🧪️tests/🐍️.py (independent SQLite oracle)

use serde::{Deserialize, Serialize};

/// 🧾️ The retained committed predecessor of a replacement funding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Predecessor { pub id: String, pub owner: String, pub kind: String, pub bytes: u64, pub phase: String }

/// 🧾️ Retains the old commitment while a delta is pending or records its settlement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Funding { pub version: u8, pub phase: String, pub predecessor: Predecessor, pub target_bytes: u64, pub context_sha256: String }

/// 🌱️ The closed child request funded by a parent allocation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Child { pub version: u8, pub allocation: String, pub parent_identity: String, pub directory: String, pub filesystem_bytes: u64, pub maximum_physical_bytes: u64, pub policy_sha256: String }

/// 💰️ One conservative charge: reserved, committed or physically retiring.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Allocation {
    #[serde(default, skip_serializing_if = "Option::is_none")] pub funding: Option<Funding>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub child: Option<Child>,
    pub id: String, pub owner: String, pub kind: String, pub bytes: u64, pub phase: String,
}

/// 📚️ The projected event stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State { pub version: u8, pub sequence: u64, pub allocations: Vec<Allocation> }

/// 🕊️ The exact committed childless persistent State charge that left the volume, with the digest of the destination backing that took it over.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Release { pub expected_sequence: u64, pub allocation: Allocation, pub destination_sha256: String }

/// 📨️ One custody event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Event {
    Reserved { allocation: Allocation },
    Committed { id: String },
    Retiring { id: String },
    Retired { id: String },
    Checkpoint { state: State },
    #[serde(rename_all = "camelCase")] Rebudgeted { expected_sequence: u64, allocation: Allocation, bytes: u64 },
    #[serde(rename_all = "camelCase")] Regrown { expected_sequence: u64, allocation: Allocation, bytes: u64 },
    PersistentStateReleased(Release),
    #[serde(rename_all = "camelCase")] FundingReserved { expected_sequence: u64, allocation: Allocation },
    #[serde(rename_all = "camelCase")] FundingSettled { expected_sequence: u64, allocation: Allocation },
    #[serde(rename_all = "camelCase")] FundingAborted { expected_sequence: u64, allocation: Allocation },
}

const KINDS: [&str; 5] = ["compiler-workspace", "compiler-state", "persistent-state", "artifact-publication", "artifact-restore"];

/// 🧲️ Starts an empty projection.
pub fn state() -> State { State { version: 1, sequence: 0, allocations: Vec::new() } }

/// ⚖️ Counts reserved, committed and retiring allocations equally.
pub fn used_bytes(state: &State) -> Result<u64, String> { state.allocations.iter().try_fold(0u64, |sum, row| sum.checked_add(row.bytes).ok_or_else(|| "Native storage capacity overflow".to_owned())) }

fn same(left: &Allocation, right: &Allocation) -> bool { left.id == right.id && left.owner == right.owner && left.kind == right.kind && left.bytes == right.bytes && left.phase == right.phase }

fn matches(actual: Option<&Allocation>, expected: &Predecessor) -> bool {
    actual.is_some_and(|row| row.child.is_none() && row.kind == "artifact-publication" && row.phase == "committed" && row.id == expected.id && row.owner == expected.owner && row.bytes == expected.bytes && expected.kind == "artifact-publication" && expected.phase == "committed")
}

const REPLACEMENT: &str = "storage.exact-native-replacement-funding-association-required";

/// 🧮️ Rejects dangling or multiply charged replacement associations.
pub fn require_funding_state(allocations: &[Allocation]) -> Result<(), String> {
    let mut held = Vec::new();
    for row in allocations {
        let Some(funding) = &row.funding else { continue };
        if row.kind != "artifact-publication" || row.child.is_some() || row.owner != funding.predecessor.owner || funding.predecessor.id == row.id || funding.target_bytes <= funding.predecessor.bytes { return Err(REPLACEMENT.to_owned()); }
        if funding.phase == "reserved" {
            if row.phase != "reserved" || row.bytes != funding.target_bytes - funding.predecessor.bytes || held.contains(&funding.predecessor.id) || !matches(allocations.iter().find(|value| value.id == funding.predecessor.id), &funding.predecessor) { return Err("storage.retained-committed-predecessor-and-exact-reserved-delta".to_owned()); }
            held.push(funding.predecessor.id.clone());
        } else if row.phase == "reserved" || row.bytes != funding.target_bytes || allocations.iter().any(|value| value.id == funding.predecessor.id) { return Err("storage.exact-settled-native-replacement-funding-without-retained".to_owned()); }
    }
    Ok(())
}

fn funding_event(state: &State, kind: &str, expected: u64, selected: &Allocation, capacity: u64) -> Result<Vec<Allocation>, String> {
    if state.sequence != expected { return Err("storage.exact-native-funding-journal-predecessor-required".to_owned()); }
    let funding = selected.funding.as_ref().filter(|funding| funding.phase == "reserved" && selected.kind == "artifact-publication" && selected.phase == "reserved" && selected.child.is_none() && matches(state.allocations.iter().find(|row| row.id == funding.predecessor.id), &funding.predecessor)).ok_or("storage.actual-committed-funding-predecessor-required")?;
    let mut allocations = state.allocations.clone();
    if kind == "funding-reserved" {
        let used = used_bytes(state)?;
        if allocations.iter().any(|row| row.id == selected.id) || allocations.iter().any(|row| row.funding.as_ref().is_some_and(|other| other.phase == "reserved" && other.predecessor.id == funding.predecessor.id)) || selected.owner != funding.predecessor.owner || funding.target_bytes <= funding.predecessor.bytes || selected.bytes != funding.target_bytes - funding.predecessor.bytes || selected.bytes > capacity.saturating_sub(used) { return Err("storage.available-exact-replacement-capacity-delta-required".to_owned()); }
        allocations.push(selected.clone());
        return Ok(allocations);
    }
    let current = allocations.iter().find(|row| row.id == selected.id).filter(|row| same(row, selected) && row.funding.as_ref() == Some(funding)).cloned().ok_or("storage.exact-current-reserved-replacement-required")?;
    allocations.retain(|row| row.id != selected.id);
    if kind == "funding-aborted" { return Ok(allocations); }
    allocations.retain(|row| row.id != funding.predecessor.id);
    allocations.push(Allocation { bytes: funding.target_bytes, phase: "committed".to_owned(), funding: Some(Funding { phase: "settled".to_owned(), ..funding.clone() }), ..current });
    Ok(allocations)
}

fn closed(row: &Allocation) -> Result<(), String> {
    if !KINDS.contains(&row.kind.as_str()) || !["reserved", "committed", "retiring"].contains(&row.phase.as_str()) || row.id.is_empty() { return Err("Invalid native storage allocation".to_owned()); }
    Ok(())
}

/// 🛂️ Applies one custody event only when the complete conservative allocation fits.
pub fn apply(state: &State, event: &Event, capacity: u64) -> Result<State, String> {
    state.allocations.iter().try_for_each(closed)?;
    require_funding_state(&state.allocations)?;
    let lookup = |id: &str| state.allocations.iter().find(|row| row.id == id);
    match event {
        Event::Reserved { allocation } if allocation.funding.is_some() => return Err("Only the native replacement issuer creates funding associations".to_owned()),
        Event::Rebudgeted { allocation, .. } | Event::Regrown { allocation, .. } if allocation.funding.is_some() || lookup(&allocation.id).is_some_and(|row| row.funding.is_some()) => return Err("Only the native replacement issuer creates funding associations".to_owned()),
        Event::PersistentStateReleased(release) if release.allocation.funding.is_some() || lookup(&release.allocation.id).is_some_and(|row| row.funding.is_some()) => return Err("Only the native replacement issuer creates funding associations".to_owned()),
        Event::Committed { id } if lookup(id).is_some_and(|row| row.funding.is_some()) => return Err("Only the native replacement issuer creates funding associations".to_owned()),
        _ => {}
    }
    let named: Vec<&Allocation> = match event { Event::Reserved { allocation } | Event::Rebudgeted { allocation, .. } | Event::Regrown { allocation, .. } => vec![allocation], Event::PersistentStateReleased(release) => vec![&release.allocation], Event::Checkpoint { state } => state.allocations.iter().collect(), _ => Vec::new() };
    for row in state.allocations.iter().chain(named) {
        closed(row)?;
        if row.child.as_ref().is_some_and(|child| row.kind != "compiler-state" || child.allocation != row.id || child.maximum_physical_bytes >= row.bytes) { return Err("Exact child funding allocation association required".to_owned()); }
    }
    let retiring = |rows: &[Allocation]| rows.iter().any(|row| row.kind == "persistent-state" && row.phase == "retiring");
    if retiring(&state.allocations) || matches!(event, Event::Checkpoint { state } if retiring(&state.allocations)) { return Err("Persistent state cannot be retired".to_owned()); }
    if capacity < 1 { return Err("Invalid native storage capacity".to_owned()); }
    if let Event::Checkpoint { state: next } = event {
        if state.sequence != 0 || !state.allocations.is_empty() { return Err("Native storage checkpoint must begin the journal".to_owned()); }
        let mut ids: Vec<&String> = next.allocations.iter().map(|row| &row.id).collect();
        ids.sort();
        ids.dedup();
        if used_bytes(next)? > capacity || ids.len() != next.allocations.len() { return Err("Invalid native storage checkpoint capacity".to_owned()); }
        require_funding_state(&next.allocations)?;
        return Ok(next.clone());
    }
    let mut allocations = state.allocations.clone();
    let mut ids: Vec<&String> = allocations.iter().map(|row| &row.id).collect();
    ids.sort();
    ids.dedup();
    if used_bytes(state)? > capacity || ids.len() != allocations.len() { return Err("Invalid native storage capacity state".to_owned()); }
    let free = capacity.saturating_sub(used_bytes(state)?);
    let predecessor = |allocation: &Allocation| allocations.iter().position(|row| row.id == allocation.id);
    match event {
        Event::FundingReserved { expected_sequence, allocation } => allocations = funding_event(state, "funding-reserved", *expected_sequence, allocation, capacity)?,
        Event::FundingSettled { expected_sequence, allocation } => allocations = funding_event(state, "funding-settled", *expected_sequence, allocation, capacity)?,
        Event::FundingAborted { expected_sequence, allocation } => allocations = funding_event(state, "funding-aborted", *expected_sequence, allocation, capacity)?,
        Event::Reserved { allocation } => {
            if allocation.phase != "reserved" || allocations.iter().any(|row| row.id == allocation.id || row.child.as_ref().zip(allocation.child.as_ref()).is_some_and(|(left, right)| left.directory == right.directory)) { return Err("Native storage reservation identity already held".to_owned()); }
            if allocation.bytes > free { return Err("Native storage capacity exhausted".to_owned()); }
            allocations.push(allocation.clone());
        }
        Event::Rebudgeted { expected_sequence, allocation, bytes } | Event::Regrown { expected_sequence, allocation, bytes } => {
            let grow = matches!(event, Event::Regrown { .. });
            let index = predecessor(allocation).filter(|index| { let row = &allocations[*index]; state.sequence == *expected_sequence && row.phase == "committed" && row.kind == "artifact-publication" && same(row, allocation) && if grow { *bytes > row.bytes && *bytes - row.bytes <= free } else { *bytes < row.bytes } }).ok_or(if grow { "Exact committed native regrow predecessor within capacity required" } else { "Exact committed native rebudget predecessor required" })?;
            allocations[index].bytes = *bytes;
        }
        Event::PersistentStateReleased(release) => {
            let digest = release.destination_sha256.len() == 64 && release.destination_sha256.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
            let index = predecessor(&release.allocation).filter(|index| { let row = &allocations[*index]; digest && state.sequence == release.expected_sequence && row.phase == "committed" && row.kind == "persistent-state" && row.child.is_none() && row.funding.is_none() && same(row, &release.allocation) }).ok_or("Exact committed childless persistent State release predecessor required")?;
            allocations.remove(index);
        }
        Event::Committed { id } | Event::Retiring { id } | Event::Retired { id } => {
            let index = allocations.iter().position(|row| &row.id == id).ok_or("Native storage allocation not held")?;
            let row = &allocations[index];
            if row.kind == "persistent-state" && !matches!(event, Event::Committed { .. }) { return Err("Persistent state cannot be retired".to_owned()); }
            match event {
                Event::Retired { .. } => { if row.phase != "retiring" { return Err("Native storage physical retirement required".to_owned()); } allocations.remove(index); }
                Event::Committed { .. } if row.phase != "reserved" => return Err("Invalid native storage custody transition".to_owned()),
                Event::Retiring { .. } if row.phase == "retiring" => return Err("Invalid native storage custody transition".to_owned()),
                _ => allocations[index].phase = if matches!(event, Event::Committed { .. }) { "committed" } else { "retiring" }.to_owned(),
            }
        }
        Event::Checkpoint { .. } => return Err("Closed native storage transition required".to_owned()),
    }
    require_funding_state(&allocations)?;
    Ok(State { version: 1, sequence: state.sequence.checked_add(1).filter(|next| *next <= 9_007_199_254_740_991).ok_or("Native storage sequence overflow")?, allocations })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
