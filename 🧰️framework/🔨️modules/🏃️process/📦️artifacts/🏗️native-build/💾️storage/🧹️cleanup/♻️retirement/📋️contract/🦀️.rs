//! ♻️ The retirement contract of native images: the exact journal bytes that retire an empty disposable image or its sole authentically bound allocation, the check that a successful child leaves no nested child custody, and the sequencing of a disposable image run in which terminal work is funded before birth, only the body's descendants are joined before physical settlement, every failure is retained once and the first one is reported. The census of open descriptors (`lsof`) and the process-owned cleanup enrollment belong to the owned-execution layer and enter through the ports.
//! @see ../🧬️schema/🔣️.json
//! @see ../../../📜️journal/🦀️.rs

use semio_framework_native_storage_journal::{apply, state, Allocation, Event};
use serde_json::Value;
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("retirement schema"));

static STORAGE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🧬️schema/🔣️.json")).expect("storage schema"));

/// ⏱️ The reserve funded before birth for terminal work, in milliseconds.
pub fn disposable_reserve_milliseconds() -> u64 { SCHEMA["definitions"]["Protocol"]["const"]["disposableReserveMilliseconds"].as_u64().unwrap_or(10_000) }

fn lines(bytes: &[u8]) -> Result<(String, Vec<Event>), String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?.to_owned();
    if !text.is_empty() && !text.ends_with('\n') { return Err("Complete disposable allocation journal required".to_owned()); }
    let events = if text.is_empty() { Vec::new() } else { text[..text.len() - 1].split('\n').map(|line| serde_json::from_str::<Event>(line).map_err(|error| error.to_string())).collect::<Result<_, _>>()? };
    Ok((text, events))
}

/// 📜️ Derives exact retirement bytes only for an empty image or its sole authentically bound allocation.
pub fn disposable_journal(bytes: &[u8], capacity: u64, allocation: Option<&Allocation>) -> Result<Vec<u8>, String> {
    let (text, events) = lines(bytes)?;
    let mut current = events.iter().try_fold(state(), |current, event| apply(&current, event, capacity))?;
    if current.allocations.len() != usize::from(allocation.is_some()) { return Err("Exact disposable allocation census required".to_owned()); }
    let Some(allocation) = allocation else { return Ok(bytes.to_vec()) };
    let held = current.allocations[0].clone();
    if held.id != allocation.id || held.owner != allocation.owner || held.kind != allocation.kind || held.bytes != allocation.bytes || held.kind == "persistent-state" { return Err("Exact disposable allocation identity required".to_owned()); }
    let mut suffix = String::new();
    if held.phase != "retiring" {
        let event = Event::Retiring { id: held.id.clone() };
        current = apply(&current, &event, capacity)?;
        suffix += &(serde_json::to_string(&event).map_err(|error| error.to_string())? + "\n");
    }
    let retired = Event::Retired { id: held.id.clone() };
    current = apply(&current, &retired, capacity)?;
    if !current.allocations.is_empty() { return Err("Disposable allocations remain held".to_owned()); }
    Ok(format!("{text}{suffix}{}\n", serde_json::to_string(&retired).map_err(|error| error.to_string())?).into_bytes())
}

/// 🧲️ Discardable bounded allocations remain physically covered until the enclosing image is actually removed: no nested child custody may remain.
pub fn successful_child_journal(bytes: &[u8], capacity: u64) -> Result<(), String> {
    let maximum = STORAGE["definitions"]["ImageProtocol"]["const"]["journalMaximumBytes"].as_u64().unwrap_or_default();
    if bytes.len() as u64 > maximum || capacity < 1 { return Err("Finite successful child journal required".to_owned()); }
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    if !text.is_empty() && !text.ends_with('\n') { return Err("Complete successful child journal required".to_owned()); }
    let events: Vec<Event> = if text.is_empty() { Vec::new() } else { text[..text.len() - 1].split('\n').map(|line| serde_json::from_str(line).map_err(|error| error.to_string())).collect::<Result<_, _>>()? };
    let current = events.iter().try_fold(state(), |current, event| apply(&current, event, capacity))?;
    if current.allocations.iter().any(|row| row.child.is_some()) { return Err("Nested Native child custody remains held".to_owned()); }
    Ok(())
}

/// 🔌️ Sequences physical owner implementations of a disposable image; a supplied model port confers no real native authority.
pub trait DisposablePort {
    type Image;
    fn open(&self) -> Result<Self::Image, String>;
    fn close(&self, image: &Self::Image) -> Result<(), String>;
    fn begin_cleanup(&self) -> Result<(), String>;
    fn retire(&self, allocation: Option<&Allocation>) -> Result<(), String>;
    fn unresolved(&self, failure: &str) -> Result<(), String>;
}

/// 🛟️ Funds terminal work before birth and joins only body descendants before private physical settlement; reports the first failure and returns every failure retained once, in order.
pub fn run_disposable<P: DisposablePort, T>(port: &P, body: impl FnOnce(&P::Image) -> Result<(T, Option<Allocation>), String>) -> (Result<T, String>, Vec<String>) {
    let mut failures: Vec<String> = Vec::new();
    let mut retain = |error: String| if !failures.contains(&error) { failures.push(error); };
    let (mut value, mut allocation, mut opened) = (None, None, None);
    match port.open() {
        Ok(image) => { match body(&image) { Ok((result, bound)) => { value = Some(result); allocation = bound; } Err(error) => retain(error) } opened = Some(image); }
        Err(error) => retain(error),
    }
    if let Some(image) = &opened { if let Err(error) = port.close(image) { retain(error); } }
    if let Err(error) = port.begin_cleanup() { retain(error); }
    if let Err(error) = port.retire(allocation.as_ref()) { retain(error.clone()); if let Err(secondary) = port.unresolved(&error) { retain(secondary); } }
    match (failures.first().cloned(), value) { (Some(primary), _) => (Err(primary), failures), (None, Some(value)) => (Ok(value), failures), (None, None) => (Err("No disposable result".to_owned()), failures) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
