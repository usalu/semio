//! 🎟️ Projects an existing graph charge from the physical store journal.

use crate::{StoreIdentity, StoreIdentityError, observation_error};
use semio_framework_filesystem_workspace::{EntryFacts, IndexedRead, Workspace};
use semio_framework_schema_validator::{JsonBufferBounds, JsonValue, OwnedJsonSchemaValidator, SchemaError, parse_bounded_buffer};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::LazyLock;

const RECEIPT_SCHEMA: &str = include_str!("../🧬️schema/🔣️.json");
const RECEIPT_LIMIT: u64 = 2048;
const ADVANCED: [&str; 3] = ["child", "namespace", "funding"];
const SIMPLE: [&str; 4] = ["reserved", "rebudgeted", "regrown", "checkpoint"];
const PHASES: [&str; 3] = ["committed", "retiring", "retired"];

#[derive(Clone, Copy, Debug)]
pub(crate) enum Charge { Graph, Diagnostics, Products }

impl Charge {
    fn receipt(self) -> &'static str { match self { Self::Graph => "graph.json", Self::Diagnostics => "diagnostics.json", Self::Products => "products.json" } }
    fn owner(self) -> &'static str { match self { Self::Graph => "repository:graph-store", Self::Diagnostics => "repository:diagnostics-store", Self::Products => "repository:products-store" } }
    pub(crate) fn partition(self) -> &'static str { match self { Self::Graph => "graph", Self::Diagnostics => "diagnostics", Self::Products => "products" } }
}

struct Contract {
    receipt: OwnedJsonSchemaValidator,
    event: OwnedJsonSchemaValidator,
    journal: String,
    mapping_resource: String,
    maximum: u64,
    safe_integer: u64,
}

pub(crate) use semio_framework_native_storage_contract::definitions as storage_definitions;

static CONTRACT: LazyLock<Contract> = LazyLock::new(|| {
    let definitions = storage_definitions();
    let mut allocation = definitions["Allocation"].clone();
    let properties = allocation.as_object_mut().unwrap().get_mut("properties").unwrap().as_object_mut().unwrap();
    for field in ADVANCED { assert!(properties.remove(field).is_some()); }
    let mut event = definitions["Event"].clone();
    let Some(JsonValue::Array(branches)) = event.as_object_mut().unwrap().get_mut("oneOf") else {
        panic!("native storage event branches");
    };
    branches.retain(|branch| {
        let kind = &branch["properties"]["type"];
        kind["const"].as_str().is_some_and(|tag| SIMPLE.contains(&tag)) ||
            kind["enum"].as_array().is_some_and(|rows| rows.iter().map(JsonValue::as_str).eq(PHASES.into_iter().map(Some)))
    });
    assert_eq!(branches.len(), 5);
    let mut schema = decode(r##"{"$ref":"#/definitions/Event","definitions":{}}"##, 128, &|| false).unwrap();
    let subset = schema.as_object_mut().unwrap().get_mut("definitions").unwrap().as_object_mut().unwrap();
    subset.insert("Allocation", allocation);
    subset.insert("State", definitions["State"].clone());
    subset.insert("Event", event);
    let mut receipt = decode(RECEIPT_SCHEMA, RECEIPT_SCHEMA.len(), &|| false).expect("cache charge schema");
    receipt.as_object_mut().unwrap().remove("definitions");
    let bound = &definitions["CleanupProtocol"]["const"]["journalMaximumBytes"];
    assert_eq!(bound, &definitions["ImageProtocol"]["const"]["journalMaximumBytes"]);
    Contract {
        receipt: OwnedJsonSchemaValidator::compile_value(&receipt).expect("cache charge validator"),
        event: OwnedJsonSchemaValidator::compile_value(&schema).expect("plain storage event validator"),
        journal: definitions["FundingInitializationProtocol"]["const"]["journalName"].as_str().unwrap().to_owned(),
        mapping_resource: definitions["MappingProtocol"]["const"]["resource"].as_str().unwrap().to_owned(),
        maximum: bound.as_u64().unwrap(),
        safe_integer: definitions["State"]["properties"]["sequence"]["maximum"].as_u64().unwrap(),
    }
});

/// 🧭️ Returns the authored mounted storage mapping lease namespace.
pub(crate) fn mapping_resource_prefix() -> &'static str { &CONTRACT.mapping_resource }

/// 🧮️ Returns the original mounted mapping descendant count limit.
pub(crate) fn maximum_mapping_descendants() -> usize {
    storage_definitions()["MappingProtocol"]["const"]["maximumDescendants"].as_u64().unwrap() as usize
}

/// 🚦️ Reports a refused or interrupted graph charge observation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GraphReservationError { Unavailable, Changed, Cancelled, Invalid, Unsupported }

use GraphReservationError::{Cancelled, Changed, Invalid, Unavailable, Unsupported};

impl From<StoreIdentityError> for GraphReservationError {
    fn from(error: StoreIdentityError) -> Self {
        match error {
            StoreIdentityError::Unavailable => Unavailable,
            StoreIdentityError::Changed => Changed,
            StoreIdentityError::Cancelled => Cancelled,
        }
    }
}

/// 🧾️ Describes the exact committed graph allocation and its observed record stamps.
#[derive(Debug)]
pub struct GraphReservation {
    charge: Charge,
    identity: StoreIdentity,
    receipt: EntryFacts,
    journal: EntryFacts,
    allocation: String,
    bytes: u64,
    sequence: u64,
}

impl GraphReservation {
    /// 🔖️ Returns the allocation named by the original graph charge receipt.
    pub fn allocation_id(&self) -> &str { &self.allocation }

    /// 📦️ Returns the committed graph artifact quota in bytes.
    pub fn bytes(&self) -> u64 { self.bytes }

    /// 🔢️ Returns the sequence of the verified journal projection.
    pub fn sequence(&self) -> u64 { self.sequence }

    /// 🔁️ Rechecks the original backing and both records while the caller still holds custody.
    pub fn recheck(&self, root: &Path, backing: &Path, cancelled: &dyn Fn() -> bool) -> Result<(), GraphReservationError> {
        let directory = directory(self.identity, root, backing, cancelled)?;
        for (name, maximum, expected) in [(self.charge.receipt(), RECEIPT_LIMIT, &self.receipt),
            (CONTRACT.journal.as_str(), CONTRACT.maximum, &self.journal)] {
            if &record(&directory, self.identity, name, maximum, cancelled)? != expected { return Err(Changed); }
        }
        Ok(self.identity.recheck(root, backing, cancelled)?)
    }
}

impl StoreIdentity {
    /// 🗝️ Derives the journal lease resource for the verified persistent mounted-image receiver.
    pub fn mounted_journal_resource(&self) -> Result<String, StoreIdentityError> {
        let (device, inode) = self.backing;
        let mounted_device = self.root.0;
        let bytes = self.backing_bytes;
        if device == mounted_device || [device, inode, bytes, mounted_device].into_iter().any(|value| value > CONTRACT.safe_integer) {
            return Err(StoreIdentityError::Unavailable);
        }
        Ok(format!("native-storage:[{device},{inode},{bytes},{mounted_device}]"))
    }

    /// 📔️ Observes the charge and ordinary journal while the caller holds the original store's admitted leases.
    pub fn read_graph_reservation(&self, root: &Path, backing: &Path, capacity_bytes: u64, artifact_bytes: u64, cancelled: &dyn Fn() -> bool) -> Result<GraphReservation, GraphReservationError> {
        self.read_reservation(root,backing,capacity_bytes,artifact_bytes,Charge::Graph,cancelled)
    }

    pub(crate) fn read_reservation(&self, root:&Path, backing:&Path, capacity_bytes:u64, artifact_bytes:u64, charge:Charge, cancelled:&dyn Fn()->bool) -> Result<GraphReservation,GraphReservationError> {
        let directory = directory(*self, root, backing, cancelled)?;
        let name = charge.receipt();
        let receipt = record(&directory, *self, name, RECEIPT_LIMIT, cancelled)?;
        let journal = record(&directory, *self, &CONTRACT.journal, CONTRACT.maximum, cancelled)?;
        let quote = read(&directory, name, RECEIPT_LIMIT, &receipt, cancelled)?;
        let events = read(&directory, &CONTRACT.journal, CONTRACT.maximum, &journal, cancelled)?;
        let (allocation, sequence) = project_charge(&quote, &events, capacity_bytes, artifact_bytes, charge, cancelled)?;
        let proof = GraphReservation { charge, identity: *self, receipt, journal, allocation, bytes: artifact_bytes, sequence };
        proof.recheck(root, backing, cancelled)?;
        Ok(proof)
    }
}

fn directory(identity: StoreIdentity, root: &Path, backing: &Path, cancelled: &dyn Fn() -> bool) -> Result<Workspace, GraphReservationError> {
    identity.recheck(root, backing, cancelled)?;
    let directory = Workspace::new(root).map_err(observation_error)?;
    if directory.root_identity().map_err(observation_error)? != identity.root { return Err(Changed); }
    Ok(directory)
}

fn record(directory: &Workspace, identity: StoreIdentity, name: &str, maximum: u64, cancelled: &dyn Fn() -> bool) -> Result<EntryFacts, GraphReservationError> {
    let entry = directory.entry_facts(name, cancelled).map_err(observation_error)?.ok_or(Unavailable)?;
    if entry.directory || entry.link_count() != 1 || entry.physical_identity().0 != identity.root.0 || entry.byte_length() > maximum {
        return Err(Unavailable);
    }
    Ok(entry)
}

pub(crate) fn read(directory: &Workspace, name: &str, maximum: u64, facts: &EntryFacts, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, GraphReservationError> {
    let mut bytes = Vec::with_capacity(facts.byte_length() as usize);
    let actual = directory.observe_entry_bytes(name, maximum, facts, cancelled, &mut |part| bytes.extend_from_slice(part)).map_err(observation_error)?;
    if actual != IndexedRead::Observed { return Err(Changed); }
    Ok(bytes)
}

fn check(cancelled: &dyn Fn() -> bool) -> Result<(), GraphReservationError> {
    if cancelled() { Err(Cancelled) } else { Ok(()) }
}

fn decode(text: &str, maximum: usize, cancelled: &dyn Fn() -> bool) -> Result<JsonValue, GraphReservationError> {
    let interrupted = Cell::new(false);
    let value = parse_bounded_buffer(text, JsonBufferBounds::for_bytes(maximum), &|| {
        interrupted.set(interrupted.get() || cancelled());
        interrupted.get()
    });
    if interrupted.get() { return Err(Cancelled); }
    value.map_err(|_| Invalid)
}

fn validate(schema: &OwnedJsonSchemaValidator, value: &JsonValue, cancelled: &dyn Fn() -> bool) -> Result<(), GraphReservationError> {
    schema.validate_value_observing(value, &Default::default(), cancelled).map(|_| ()).map_err(|error|
        if matches!(error, SchemaError::Cancelled) { Cancelled } else { Invalid })
}

#[derive(PartialEq)]
struct Allocation {
    owner: String,
    kind: String,
    phase: String,
    bytes: u64,
}

impl Allocation {
    fn capture(row: &JsonValue) -> Result<Self, GraphReservationError> {
        Ok(Self {
            owner: string(row, "owner")?.into(),
            kind: string(row, "kind")?.into(),
            phase: string(row, "phase")?.into(),
            bytes: integer(row, "bytes")?,
        })
    }

    fn is_committed_artifact(&self) -> bool {
        self.phase == "committed" && self.kind == "artifact-publication"
    }
}

fn string<'a>(row: &'a JsonValue, field: &str) -> Result<&'a str, GraphReservationError> {
    row[field].as_str().ok_or(Invalid)
}

fn integer(row: &JsonValue, field: &str) -> Result<u64, GraphReservationError> {
    row[field].as_u64().ok_or(Invalid)
}

fn plain(row: &JsonValue) -> bool {
    row.as_object().is_none_or(|fields| ADVANCED.iter().all(|field| !fields.contains_key(field)))
}

#[derive(Default)]
struct Journal {
    rows: BTreeMap<String, Allocation>,
    sequence: u64,
    used: u64,
}

impl Journal {
    fn insert(&mut self, value: &JsonValue, capacity: u64) -> Result<(), GraphReservationError> {
        let id = string(value, "id")?;
        let row = Allocation::capture(value)?;
        if self.rows.contains_key(id) || row.kind == "persistent-state" && row.phase == "retiring" { return Err(Invalid); }
        self.used = within(self.used + row.bytes, capacity)?;
        self.rows.insert(id.into(), row);
        Ok(())
    }

    fn apply(&mut self, event: &JsonValue, capacity: u64, cancelled: &dyn Fn() -> bool) -> Result<(), GraphReservationError> {
        let kind = string(event, "type")?;
        if kind == "namespace-created" || kind.starts_with("funding-") || !plain(&event["allocation"]) {
            return Err(Unsupported);
        }
        let checkpoint = event["state"]["allocations"].as_array();
        if let Some(rows) = checkpoint {
            for row in rows {
                check(cancelled)?;
                if !plain(row) { return Err(Unsupported); }
            }
        }
        validate(&CONTRACT.event, event, cancelled)?;
        match kind {
            "checkpoint" => {
                if self.sequence != 0 || !self.rows.is_empty() { return Err(Invalid); }
                for row in checkpoint.ok_or(Invalid)? {
                    check(cancelled)?;
                    self.insert(row, capacity)?;
                }
                self.sequence = integer(&event["state"], "sequence")?;
                return Ok(());
            }
            "reserved" => {
                if string(&event["allocation"], "phase")? != "reserved" { return Err(Invalid); }
                self.insert(&event["allocation"], capacity)?;
            }
            "rebudgeted" | "regrown" => {
                let previous = &event["allocation"];
                let row = self.rows.get_mut(string(previous, "id")?).ok_or(Invalid)?;
                let bytes = integer(event, "bytes")?;
                if self.sequence != integer(event, "expectedSequence")? || !row.is_committed_artifact() ||
                    *row != Allocation::capture(previous)? ||
                    (kind == "rebudgeted" && bytes >= row.bytes) || (kind == "regrown" && bytes <= row.bytes) {
                    return Err(Invalid);
                }
                self.used = within(self.used - row.bytes + bytes, capacity)?;
                row.bytes = bytes;
            }
            "committed" | "retiring" | "retired" => {
                let id = string(event, "id")?;
                let row = self.rows.get_mut(id).ok_or(Invalid)?;
                match kind {
                    "committed" if row.phase == "reserved" => row.phase = kind.into(),
                    "retiring" if row.kind != "persistent-state" && row.phase != "retiring" => row.phase = kind.into(),
                    "retired" if row.kind != "persistent-state" && row.phase == "retiring" => {
                        self.used -= row.bytes;
                        self.rows.remove(id);
                    }
                    _ => return Err(Invalid),
                }
            }
            _ => return Err(Invalid),
        }
        self.sequence = within(self.sequence + 1, CONTRACT.safe_integer)?;
        Ok(())
    }
}

fn within(bytes: u64, capacity: u64) -> Result<u64, GraphReservationError> {
    if bytes <= capacity { Ok(bytes) } else { Err(Invalid) }
}

#[cfg(test)]
fn project(quote: &[u8], events: &[u8], capacity: u64, bytes: u64, cancelled: &dyn Fn() -> bool) -> Result<(String, u64), GraphReservationError> {
    project_charge(quote,events,capacity,bytes,Charge::Graph,cancelled)
}

fn project_charge(quote:&[u8],events:&[u8],capacity:u64,bytes:u64,charge:Charge,cancelled:&dyn Fn()->bool) -> Result<(String,u64),GraphReservationError> {
    check(cancelled)?;
    if capacity == 0 || capacity > CONTRACT.safe_integer || bytes > capacity { return Err(Invalid); }
    let receipt = decode(std::str::from_utf8(quote).map_err(|_| Invalid)?, RECEIPT_LIMIT as usize, cancelled)?;
    validate(&CONTRACT.receipt, &receipt, cancelled)?;
    if receipt["owner"].as_str() != Some(charge.owner()) || receipt["bytes"].as_u64() != Some(bytes) { return Err(Invalid); }
    let id = string(&receipt, "allocation")?;
    let text = std::str::from_utf8(events).map_err(|_| Invalid)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut journal = Journal::default();
    for line in text.strip_suffix('\n').ok_or(Invalid)?.split('\n') {
        check(cancelled)?;
        journal.apply(&decode(line, CONTRACT.maximum as usize, cancelled)?, capacity, cancelled)?;
    }
    check(cancelled)?;
    let row = journal.rows.get(id).ok_or(Invalid)?;
    if row.owner != charge.owner() || !row.is_committed_artifact() || row.bytes != bytes { return Err(Invalid); }
    Ok((id.into(), journal.sequence))
}

#[cfg(test)]
#[path = "🧪️tests/📖️recovered/🦀️.rs"]
mod tests;
