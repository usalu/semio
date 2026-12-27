//! 🧭️ IO mechanism: the typed serializer and deserializer vtable registry, routing, execution and identification.
//!
//! This file is the body of the `io_mechanism` module; the root mounts it as a module and keeps its documentation.

pub use semio_framework_io_control::{IoRunControl, IoNativeDirection};
use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText as _;
use semio_framework_artifact_reference::{ArtifactDialect, Dialect};
use semio_framework_io_schema::{Confidence, IoEntryDescriptor, IoError, IoFidelity, IoOutcome, IoPayload, IoResult, IoRoute, SQLITE_SNAPSHOT, best_io_route, IO_ROUTE_MAX_HOPS};
use semio_framework_io_sqlite_snapshot::{SnapshotEncoding, SqliteDatabase, SqliteDatabaseLimits, SqliteRow, SqliteTable, SqliteValue, SqliteSnapshotProgress, SqliteSnapshotControl, SqliteSnapshotPhase, export_sqlite_database, import_sqlite_database, export_sqlite_database_controlled, import_sqlite_database_controlled};
use semio_framework_diagnostic::Diagnostic;
use semio_os_store_space_history::io::sqlite::snapshot::settlement::TypedFileSettlement;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_framework_value::retirement::RetireOwned as _;
use semio_os_store_codec_registry::lifted_sqlite_snapshot_workspace::staged;
use semio_os_store_codec_registry::sqlite_snapshot_retirement::settle;
use std::collections::BTreeMap;
use std::sync::RwLock;

#[path="../📤️serialization/📦️owned/🦀️.rs"]
pub mod owned_serialization;
pub use owned_serialization::{io_begin_owned_serialization, io_owned_serialization_demand, OwnedSerializerAdmission, OwnedSerializerChildren, OwnedSerializerFactory, OwnedSerializerJob, OwnedSerializerOutput, OwnedSerializerOutputHandoff, OwnedSerializerFaultHandoff, OwnedSerializerRefusal, OwnedSerializerRequest, OwnedSerializerStep};
use owned_serialization::same_owned_serializer;

//#region 🔖️Traits
/// 🎹️ A typed native-value → foreign-payload encoder. `INTO`/`FIDELITY` are the foreign
/// dialect and the strongest fidelity this serializer achieves. `children` are the owned members of a composed native (design
/// §20.15: composed content is read on read, never through the parent's local owner) — the empty view for any other native.
pub trait Serializer<S> {
    const INTO: Dialect;
    const FIDELITY: IoFidelity;
    /// 🏭️ Declares the native retained-owner factory a serializer registers, or none when it only serializes through the borrowed path.
    const OWNED_FACTORY: Option<OwnedSerializerFactory> = None;
    fn serialize(from: &S, children: &ArchiveChildren, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoResult<IoPayload>>;
}

/// 🎹️ A typed foreign-payload → native-value decoder. `FROM`/`FIDELITY` are the foreign
/// dialect and the strongest fidelity this deserializer achieves. `CONFORMANCE` is D5's
/// `SubsetValidator` replacement, run by `deserializer_entry`/`deserializer_entry_text` right
/// after a successful `deserialize` — an addition beyond the ticket's literal trait sketch: an
/// `IoEntry.run`'s bare-`fn`-pointer field cannot capture a runtime `conformance` CONSTRUCTOR
/// PARAMETER (a closure that closes over any value, even a `Copy` fn pointer, cannot coerce to
/// a bare `fn` pointer), so a compile-time-resolvable associated const is the only channel that
/// keeps `IoEntry.run` a true, non-capturing function pointer.
pub trait Deserializer<S> {
    const FROM: Dialect;
    const FIDELITY: IoFidelity;
    const CONFORMANCE: Option<fn(&S) -> Vec<Diagnostic>> = None;
    fn sniff(_payload: &IoPayload) -> impl std::future::Future<Output = Confidence> + Send {
        std::future::ready(Confidence::None)
    }
    fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoResult<S>>;
}
//#endregion 🔖️Traits

//#region 🔖️ArchiveChildren
/// 🪆️ Borrows the original admitted composed members without cloning their backing or bypassing their decoder.
#[derive(Debug,Default,PartialEq,Eq)]
pub struct ArchiveChildren{members:Vec<semio_os_channel::OwnedDocumentMemberPackEntry>}
/// 🚫️ Refuses an ambiguous ownership edge or a child whose archived identity differs.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ArchiveChildLookupError{Ambiguous,ReferenceMismatch}

impl ArchiveChildren{
    /// 🈳️ Provides a view with no owned child backing.
    pub const fn empty()->Self{Self{members:Vec::new()}}
    /// 📋️ Borrows each exact slot and child identity in original archive order.
    pub fn slots(&self)->impl Iterator<Item=(&str,&str)>{self.members.iter().map(|member|(member.owner.slot.as_str(),member.owner.child_id.as_str()))}
    /// 🪪️ Borrows the child's complete original archived dialect without materializing it.
    pub fn reference(&self,slot:&str,child_id:&str)->Option<&semio_os_channel::DocumentArchiveArtifactRef>{self.find(slot,child_id).map(|member|&member.reference)}
    /// 📨️ Borrows the original envelope for the selected registered controlled child receiver.
    pub fn envelope(&self,slot:&str,child_id:&str)->Option<&[u8]>{self.find(slot,child_id).map(|member|member.envelope_pack.as_slice())}
    /// 🧷️ Resolves one complete ownership edge and its original envelope, refusing ambiguous or mismatched children.
    pub fn owned_member(&self,parent:&semio_framework_artifact_reference::ArtifactRef,slot:&str,child_id:&str,expected:&semio_framework_artifact_reference::ArtifactRef)->Result<Option<(&semio_os_channel::DocumentArchiveArtifactRef,&[u8])>,ArchiveChildLookupError>{
        let same=|archived:&semio_os_channel::DocumentArchiveArtifactRef,reference:&semio_framework_artifact_reference::ArtifactRef| archived.artifact_id==reference.artifact_id&&archived.artifact_kind==reference.dialect.artifact_kind&&archived.standard==reference.dialect.standard&&archived.subset==reference.dialect.subset;
        let mut matches=self.members.iter().filter(|member|same(&member.owner.parent,parent)&&member.owner.slot==slot&&member.owner.child_id==child_id);
        let Some(member)=matches.next() else{return Ok(None)};
        if matches.next().is_some(){return Err(ArchiveChildLookupError::Ambiguous)}
        if !same(&member.reference,expected){return Err(ArchiveChildLookupError::ReferenceMismatch)}
        Ok(Some((&member.reference,member.envelope_pack.as_slice())))
    }
    fn find(&self,slot:&str,child_id:&str)->Option<&semio_os_channel::OwnedDocumentMemberPackEntry>{self.members.iter().find(|member|member.owner.slot==slot&&member.owner.child_id==child_id)}
}

/// 📨️ A binary native payload split into the parent's native bytes and its owned children: a composed artifact's head carrier
/// (`semio_os_channel::encode_document_archive_bytes` of `{parent HEAD native, empty parent history, members}`, first byte
/// [`semio_os_channel::DOCUMENT_ARCHIVE_VERSION`]) yields its parent bytes and members; any other payload is the parent alone.
fn native_carrier<'a>(bytes: &'a [u8],control:&mut semio_framework_io_control::NativeSnapshotDecodeOwner<'_, '_>) -> Result<(std::borrow::Cow<'a, [u8]>, ArchiveChildren), IoError> {
    if bytes.first() != Some(&semio_os_channel::DOCUMENT_ARCHIVE_VERSION) {
        return Ok((std::borrow::Cow::Borrowed(bytes), ArchiveChildren::empty()));
    }
    let mut head = None;
    semio_os_channel::decode_document_archive_head_controlled(bytes, &mut head, control).result.map_err(IoError::from)?;
    let archive = head.ok_or_else(|| IoError::from_value_error(ValueError::literal(ValueRefusalKind::InvariantViolated, "document archive head decode produced no archive")))?;
    Ok((std::borrow::Cow::Owned(archive.parent_pack), ArchiveChildren { members: archive.members }))
}
//#endregion 🔖️ArchiveChildren

//#region 🔖️DslTxtCarrier
/// 🗒️ Serialize any `ArtifactDsl` document as UTF-8 carrier text (stdio.txt body law).
pub fn serialize_dsl_txt<S: pack::snapshot::ArtifactDsl>(from: &S) -> IoResult<IoPayload> {
    Ok(IoOutcome::clean(IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(from))))
}

/// 📃️ Parse carrier text (or UTF-8 binary) back into an `ArtifactDsl` document.
pub fn deserialize_dsl_txt<S: pack::snapshot::ArtifactDsl>(payload: &IoPayload) -> IoResult<S> {
    let text = match payload {
        IoPayload::Text(text) => text.as_str(),
        IoPayload::Binary(bytes) => std::str::from_utf8(bytes).map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, error.to_string())))?,
    };
    S::parse_dsl(text).map(IoOutcome::clean).map_err(text_refusal)
}

fn refusal(kind: ValueRefusalKind, message: &'static str) -> IoError { IoError::from_value_error(ValueError::literal(kind, message)) }

fn text_refusal(error: semio_framework_diagnostic::TextError) -> IoError {
    let mut callback = |_| true;
    let mut control = semio_framework_value::NativeEncodeControl::new(isize::MAX as usize, &mut callback);
    IoError::from_text_error_controlled(error, &mut control).unwrap_or_else(IoError::from_value_error)
}
//#endregion 🔖️DslTxtCarrier

//#region 🔖️Entry
/// 🧲️ The side of an entry that is the registering artifact's native dialect, declared by the constructor and never inferred: an
/// `Export` entry serializes out of it (`from` is native), an `Import` entry deserializes into it (`into` is native).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum IoEntryDirection {
    Export,
    Import,
}

/// 🧾️ Type-erased io vtable row: one directed hop `from -> into` at a declared `fidelity`, its native side `direction`, an
/// optional `sniff` (carrier-dialect identification), and the erased `run` this hop executes.
pub struct IoEntry {
    pub owned_serializer: Option<OwnedSerializerFactory>,
    pub from: Dialect,
    pub into: Dialect,
    pub fidelity: IoFidelity,
    pub direction: IoEntryDirection,
    pub sniff: Option<fn(&IoPayload) -> Confidence>,
    pub run: fn(&IoPayload, &mut IoRunControl<'_, '_>) -> IoResult<IoPayload>,
}

fn same_io_entry(left: &IoEntry, right: &IoEntry) -> bool {
    let same_sniff = match (left.sniff, right.sniff) {
        (Some(a), Some(b)) => std::ptr::fn_addr_eq(a, b),
        (None, None) => true,
        _ => false,
    };
    ArtifactDialect::from(left.from) == ArtifactDialect::from(right.from) && ArtifactDialect::from(left.into) == ArtifactDialect::from(right.into) && left.fidelity == right.fidelity && left.direction == right.direction && same_sniff && std::ptr::fn_addr_eq(left.run, right.run) && same_owned_serializer(left.owned_serializer,right.owned_serializer)
}

fn descriptor_of(entry: &IoEntry) -> IoEntryDescriptor {
    IoEntryDescriptor { from: ArtifactDialect::from(entry.from), into: ArtifactDialect::from(entry.into), fidelity: entry.fidelity, sniffs: entry.sniff.is_some() }
}
//#endregion 🔖️Entry

//#region 🔖️Registry
pub(super) type EntryKey = (ArtifactDialect, ArtifactDialect);
pub(super) type EntryMap = BTreeMap<EntryKey, &'static IoEntry>;

static IO_MECHANISM_REGISTRY: std::sync::OnceLock<RwLock<EntryMap>> = std::sync::OnceLock::new();

pub(super) fn io_mechanism_registry() -> &'static RwLock<EntryMap> {
    IO_MECHANISM_REGISTRY.get_or_init(|| RwLock::new(BTreeMap::new()))
}

/// 🧷️ Exact domain identity and semantic snapshot provider published by artifact assembly.
#[derive(Clone)]
pub struct NativeSnapshotRegistration {
    pub dialect: ArtifactDialect,
    pub codec: semio_os_store_text_io::ArtifactCodec,
}

impl NativeSnapshotRegistration {
    /// 🪶️ Publishes a snapshot registration only for an owner-declared relational capability.
    pub fn from_capability(dialect: ArtifactDialect, codec: semio_os_store_text_io::ArtifactCodec) -> Option<Self> {
        codec.snapshot_sqlite.as_ref()?;
        Some(Self { dialect, codec })
    }
}

pub(super) type NativeSnapshotMap = BTreeMap<ArtifactDialect, semio_os_store_text_io::ArtifactCodec>;
static NATIVE_SNAPSHOT_REGISTRY: std::sync::OnceLock<RwLock<NativeSnapshotMap>> = std::sync::OnceLock::new();

pub(super) fn native_snapshot_registry() -> &'static RwLock<NativeSnapshotMap> {
    NATIVE_SNAPSHOT_REGISTRY.get_or_init(|| RwLock::new(BTreeMap::new()))
}

pub(super) fn propose_native_snapshots(existing: &NativeSnapshotMap, registrations: &[NativeSnapshotRegistration]) -> Result<NativeSnapshotMap, IoRegistryError> {
use semio_framework_artifact_reference::io::text::artifact_reference::{DialectCoordinateText as _};

    let mut proposed = NativeSnapshotMap::new();
    for registration in registrations {
        let dialect = &registration.dialect;
        let coordinate = dialect.to_coordinate();
        if dialect == &ArtifactDialect::from(SQLITE_SNAPSHOT) || ArtifactDialect::parse_coordinate(&coordinate).as_ref() != Ok(dialect) || coordinate.chars().any(char::is_control) || registration.codec.snapshot_sqlite.is_none() {
            return Err(IoRegistryError::InvalidSnapshotDialect(dialect.clone()));
        }
        let provider = registration.codec.snapshot_sqlite.as_ref().expect("checked explicit SQLite provider");
        if !registration.codec.native_identity.validates_provider(&registration.codec.schema, Some(provider)) {
            return Err(IoRegistryError::InvalidSnapshotSchema { dialect: dialect.clone(), message: "relational capability disagrees with original native snapshot identity".to_string() });
        }
        let schema = SqliteDatabase::from_schema(&provider.schema).map_err(|error| IoRegistryError::InvalidSnapshotSchema { dialect: dialect.clone(), message: error.to_string() })?;
        if schema.tables.is_empty() || schema.tables.iter().any(|table| table.name.eq_ignore_ascii_case("semio_snapshot")) {
            return Err(IoRegistryError::InvalidSnapshotSchema { dialect: dialect.clone(), message: "artifact SQLite schema must contain domain tables and cannot claim reserved snapshot metadata".to_string() });
        }
        for current in [existing.get(dialect), proposed.get(dialect)].into_iter().flatten() {
            if current.schema != registration.codec.schema || current.native_identity != registration.codec.native_identity || current.extension != registration.codec.extension || current.pack_schema_hash != registration.codec.pack_schema_hash || !current.snapshot_sqlite.as_ref().expect("registered relational provider").identical_to(&registration.codec.snapshot_sqlite.as_ref().expect("validated relational provider")) {
                return Err(IoRegistryError::Duplicate { from: Box::new(dialect.clone()), into: Box::new(ArtifactDialect::from(SQLITE_SNAPSHOT)) });
            }
        }
        proposed.insert(dialect.clone(), registration.codec.clone());
    }
    Ok(proposed)
}

/// 🧭️ Publishes original native owners, their document codecs, and exact binding rows atomically.
pub fn register_native_snapshots_in_assembly(assembly: &semio_framework_schema_registry::assembly::Transaction, registrations: &[NativeSnapshotRegistration]) -> Result<(), crate::lifted_composer_registry::ArtifactAssemblyRegistryError> {
    let document_codecs=registrations.iter().map(|registration|registration.codec.clone()).collect();
    let document_bindings=registrations.iter().map(|registration|{
        let contributor=match &registration.codec.native_identity{semio_os_store_text_io::ArtifactNativeSnapshotIdentity::Typed{owner,..}=>owner.to_string(),semio_os_store_text_io::ArtifactNativeSnapshotIdentity::Guest{plugin_id,..}=>plugin_id.clone()};
        semio_os_store_codec_registry::composer_registry::bindings::ArtifactCodecBinding::from_codec(semio_os_store_codec_registry::composer_registry::bindings::ArtifactCodecBindingChannel::DirectNative,contributor,Some(registration.dialect.artifact_kind.clone()),Vec::new(),Some(registration.dialect.clone()),None,&registration.codec)
    }).collect();
    crate::lifted_composer_registry::commit_artifact_assembly_registry_plan(assembly,crate::lifted_composer_registry::ArtifactAssemblyRegistryPlan{document_codecs,document_bindings,native_snapshots:registrations.to_vec(),..Default::default()})
}

/// 🔎️ Checks snapshot registration conflicts before any assembly publication.
pub fn preflight_native_snapshots(registrations: &[NativeSnapshotRegistration]) -> Result<(), IoRegistryError> {
    let registry = native_snapshot_registry().read().map_err(|_| IoRegistryError::Unavailable)?;
    propose_native_snapshots(&registry, registrations).map(|_| ())
}

/// 🏛️ Resolves the exact registered dialect's handwritten semantic SQL schema.
pub fn native_snapshot_sqlite_schema(dialect: &ArtifactDialect) -> Result<String, IoRegistryError> {
    let registry = native_snapshot_registry().read().map_err(|_| IoRegistryError::Unavailable)?;
    let codec = registry.get(dialect).ok_or_else(|| IoRegistryError::InvalidSnapshotDialect(dialect.clone()))?;
    let provider = codec.snapshot_sqlite.as_ref().ok_or_else(|| IoRegistryError::InvalidSnapshotDialect(dialect.clone()))?;
    Ok(provider.schema.to_string())
}

fn snapshot_descriptor(from: ArtifactDialect, into: ArtifactDialect) -> IoEntryDescriptor {
    IoEntryDescriptor { from, into, fidelity: IoFidelity::Exact, sniffs: false }
}

fn is_sqlite_snapshot(dialect:&ArtifactDialect)->bool{dialect.artifact_kind==SQLITE_SNAPSHOT.artifact_kind&&dialect.standard.as_str()==SQLITE_SNAPSHOT.standard.0&&dialect.subset.as_str()==SQLITE_SNAPSHOT.subset.0}

fn supplemental_snapshot_entry(snapshots: &NativeSnapshotMap, from: &ArtifactDialect, into: &ArtifactDialect) -> Option<IoEntryDescriptor> {
    if (is_sqlite_snapshot(into) && snapshots.contains_key(from)) || (is_sqlite_snapshot(from) && snapshots.contains_key(into)) {
        Some(snapshot_descriptor(from.clone(), into.clone()))
    } else {
        None
    }
}

const SNAPSHOT_METADATA_SQL: &str = include_str!("../../../../../🔨️modules/🚪️io/🪶️sqlite-snapshot/🧬️schema/🗄️.sql");

fn validate_snapshot_schema(database: &SqliteDatabase, schema: &str, phase: SqliteSnapshotPhase, control: &mut SqliteSnapshotControl<'_>) -> Result<(), ValueError> {
    semio_framework_io_sqlite_snapshot::validate_sqlite_database_schema_controlled(database, schema, phase, control)
}

fn validate_snapshot_coordinate(kind: &str, standard: &str, subset: &str, control: &mut SqliteSnapshotControl<'_>, phase: SqliteSnapshotPhase) -> Result<(), ValueError> {
    if kind.is_empty() || standard.is_empty() || subset.is_empty() { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "snapshot SQLite metadata dialect is invalid")); }
    for (index, text) in [kind, standard, subset].iter().enumerate() {
        let mut position = 0usize;
        let mut characters = 0usize;
        for character in text.chars() {
            if character.is_control() || index == 0 && character == '@' || index == 2 && character == '/' { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "snapshot SQLite metadata dialect is invalid")); }
            position += character.len_utf8();
            characters += 1;
            if characters % 256 == 0 { control.checkpoint(phase, position, text.len())?; }
        }
        control.checkpoint(phase, position, text.len())?;
    }
    Ok(())
}

fn validate_snapshot_metadata<'a>(table: &'a SqliteTable, control: &mut SqliteSnapshotControl<'_>) -> Result<(&'a str, &'a str, &'a str, SnapshotEncoding), ValueError> {
    semio_framework_io_sqlite_snapshot::validate_sqlite_table_schema_controlled(table, SNAPSHOT_METADATA_SQL, SqliteSnapshotPhase::ReconstructSnapshot, control)?;
    if table.rows.len() != 1 || table.rows[0].rowid != 1 { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "snapshot SQLite metadata schema or row count is invalid")); }
    let [SqliteValue::Integer(1), SqliteValue::Text(kind), SqliteValue::Text(standard), SqliteValue::Text(subset), SqliteValue::Integer(1), SqliteValue::Text(encoding)] = table.rows[0].values.as_slice() else { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "snapshot SQLite metadata values are invalid")); };
    validate_snapshot_coordinate(kind, standard, subset, control, SqliteSnapshotPhase::ReconstructSnapshot)?;
    Ok((kind, standard, subset, SnapshotEncoding::parse(encoding)?))
}

/// 🪪️ Reads the decomposed coordinate using an operation-owned admission authority.
pub fn sqlite_snapshot_metadata(database: &SqliteDatabase) -> Result<(ArtifactDialect, SnapshotEncoding), ValueError> {
    let mut callback = |_| true;
    let mut control = SqliteSnapshotControl::new(&mut callback, SqliteDatabaseLimits::default());
    let table = database.tables.iter().find(|table| table.name == "semio_snapshot").ok_or_else(|| ValueError::new(ValueRefusalKind::InvalidValue, "SQLite file has no semantic snapshot metadata"))?;
    let (kind, standard, subset, encoding) = validate_snapshot_metadata(table, &mut control)?;
    let copy = semio_framework_io_sqlite_snapshot::transfer::copy_text;
    Ok((ArtifactDialect { artifact_kind: copy(kind, SqliteSnapshotPhase::ReconstructSnapshot, &mut control)?, standard: copy(standard, SqliteSnapshotPhase::ReconstructSnapshot, &mut control)?, subset: copy(subset, SqliteSnapshotPhase::ReconstructSnapshot, &mut control)? }, encoding))
}

/// 🪪️ Admits the literal metadata cells and their actual backing before ownership.
pub fn attach_sqlite_snapshot_metadata(database: &mut SqliteDatabase, dialect: &ArtifactDialect, encoding: SnapshotEncoding, control: &mut SqliteSnapshotControl<'_>) -> Result<(), ValueError> {
    use semio_framework_io_sqlite_snapshot::transfer::{reserve, copy_text};
    let phase = SqliteSnapshotPhase::ProjectSnapshot;
    control.checkpoint(phase, 0, 0)?;
    validate_snapshot_coordinate(&dialect.artifact_kind, &dialect.standard, &dialect.subset, control, phase)?;
    if database.tables.iter().any(|table| table.name.eq_ignore_ascii_case("semio_snapshot")) { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "domain schema cannot claim reserved snapshot metadata")); }
    let limits = control.limits();
    if database.tables.len().checked_add(1).ok_or_else(|| ValueError::new(ValueRefusalKind::WorkLimit, "snapshot table count overflow"))? > limits.max_tables || limits.max_columns < 6 { return Err(ValueError::new(ValueRefusalKind::WorkLimit, "snapshot metadata exceeds table or column limit")); }
    let mut rows = 1usize;
    let sql = SNAPSHOT_METADATA_SQL.trim().trim_end_matches(';');
    let mut bytes = 16usize.checked_add(dialect.artifact_kind.len()).and_then(|v| v.checked_add(dialect.standard.len())).and_then(|v| v.checked_add(dialect.subset.len())).and_then(|v| v.checked_add(encoding.as_str().len())).ok_or_else(|| ValueError::new(ValueRefusalKind::OwnershipLimit, "snapshot metadata byte count overflow"))?;
    let mut schema_bytes = sql.len().checked_add("semio_snapshot".len()).ok_or_else(|| ValueError::new(ValueRefusalKind::OwnershipLimit, "snapshot schema byte count overflow"))?;
    for table in &database.tables {
        schema_bytes = schema_bytes.checked_add(table.sql.len()).and_then(|v| v.checked_add(table.name.len())).ok_or_else(|| ValueError::new(ValueRefusalKind::OwnershipLimit, "snapshot schema byte count overflow"))?;
        for row in &table.rows {
            rows = rows.checked_add(1).ok_or_else(|| ValueError::new(ValueRefusalKind::WorkLimit, "snapshot row count overflow"))?;
            for value in &row.values { bytes = bytes.checked_add(match value { SqliteValue::Null => 0, SqliteValue::Integer(_) | SqliteValue::Real(_) => 8, SqliteValue::Text(text) => text.len(), SqliteValue::Blob(blob) => blob.len() }).ok_or_else(|| ValueError::new(ValueRefusalKind::OwnershipLimit, "snapshot value byte count overflow"))?; }
            if rows % 256 == 0 { control.checkpoint(phase, rows, 0)?; }
        }
    }
    control.check_rows(rows)?;
    control.check_value_bytes(bytes)?;
    if schema_bytes > limits.max_schema_bytes { return Err(ValueError::new(ValueRefusalKind::OwnershipLimit, "snapshot metadata exceeds schema byte limit")); }
    let mut values = reserve(6, control)?;
    values.push(SqliteValue::Integer(1));
    for text in [&dialect.artifact_kind, &dialect.standard, &dialect.subset] { values.push(SqliteValue::Text(copy_text(text, phase, control)?)); }
    values.push(SqliteValue::Integer(1));
    values.push(SqliteValue::Text(copy_text(encoding.as_str(), phase, control)?));
    let mut metadata_rows = reserve(1, control)?;
    metadata_rows.push(SqliteRow { rowid: 1, values });
    let name = copy_text("semio_snapshot", phase, control)?;
    let sql = copy_text(sql, phase, control)?;
    if database.tables.len() == database.tables.capacity() {
        let mut tables = reserve(database.tables.len().checked_add(1).ok_or_else(|| ValueError::new(ValueRefusalKind::WorkLimit, "snapshot table count overflow"))?, control)?;
        let total = database.tables.len();
        for (index, table) in database.tables.drain(..).enumerate() { tables.push(table); if index % 256 == 0 { control.checkpoint(phase, index, total)?; } }
        database.tables = tables;
    }
    database.tables.push(SqliteTable { name, sql, rows: metadata_rows });
    control.checkpoint(phase, rows, rows)
}

/// 🪪️ Moves validated metadata out without cloning its literal coordinate fields.
pub fn take_sqlite_snapshot_metadata_controlled(database: &mut SqliteDatabase, control: &mut SqliteSnapshotControl<'_>) -> Result<(ArtifactDialect, SnapshotEncoding), ValueError> {
    let index = database.tables.iter().position(|table| table.name == "semio_snapshot").ok_or_else(|| ValueError::new(ValueRefusalKind::InvalidValue, "SQLite file has no semantic snapshot metadata"))?;
    let (_, _, _, encoding) = validate_snapshot_metadata(&database.tables[index], control)?;
    let count = database.tables.len();
    for at in index..count - 1 { database.tables.swap(at, at + 1); if at % 256 == 0 { control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot, at, count)?; } }
    let mut table = database.tables.pop().ok_or_else(|| ValueError::new(ValueRefusalKind::InvariantViolated, "snapshot metadata disappeared"))?;
    let mut row = table.rows.pop().ok_or_else(|| ValueError::new(ValueRefusalKind::InvariantViolated, "snapshot metadata row disappeared"))?;
    let mut values = row.values.drain(..);
    values.next();
    let kind = match values.next() { Some(SqliteValue::Text(v)) => v, _ => return Err(ValueError::new(ValueRefusalKind::InvariantViolated, "snapshot metadata kind disappeared")) };
    let standard = match values.next() { Some(SqliteValue::Text(v)) => v, _ => return Err(ValueError::new(ValueRefusalKind::InvariantViolated, "snapshot metadata standard disappeared")) };
    let subset = match values.next() { Some(SqliteValue::Text(v)) => v, _ => return Err(ValueError::new(ValueRefusalKind::InvariantViolated, "snapshot metadata subset disappeared")) };
    Ok((ArtifactDialect { artifact_kind: kind, standard, subset }, encoding))
}

/// 🪪️ Extracts metadata under one operation-owned control.
pub fn take_sqlite_snapshot_metadata(database: &mut SqliteDatabase) -> Result<(ArtifactDialect, SnapshotEncoding), ValueError> {
    take_sqlite_snapshot_metadata_controlled(database, &mut SqliteSnapshotControl::new(&mut |_| true, SqliteDatabaseLimits::default()))
}
// 🐛️ terra-io-thunks: every call site below awaits this before `.read()`/`.write()` — the
// codemod that added `async` here left all five callers unfixed (the `no .await needed` case
// insert-await.py handles cannot help: cargo never reached this file to emit the diagnostic,
// see 📓️terra-io-thunks-report.md).

/// ⚠️ A duplicate `(from, into)` registration for a genuinely different entry, or a poisoned
/// registry lock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IoRegistryError {
    Duplicate { from: Box<ArtifactDialect>, into: Box<ArtifactDialect> },
    InvalidSnapshotDialect(ArtifactDialect),
    InvalidSnapshotSchema { dialect: ArtifactDialect, message: String },
    Unavailable,
}

impl std::fmt::Display for IoRegistryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
use semio_framework_artifact_reference::io::text::artifact_reference::{DialectCoordinateText as _};

        match self {
            Self::Duplicate { from, into } => write!(f, "io entry already registered for {} -> {}", from.to_coordinate(), into.to_coordinate()),
            Self::InvalidSnapshotDialect(dialect) => write!(f, "invalid native snapshot dialect {}", dialect.to_coordinate()),
            Self::InvalidSnapshotSchema { dialect, message } => write!(f, "invalid semantic SQLite schema for {}: {message}", dialect.to_coordinate()),
            Self::Unavailable => f.write_str("io mechanism registry unavailable"),
        }
    }
}
impl std::error::Error for IoRegistryError {}

// 🐛️ terra-io-thunks: was a plain `fn` calling the now-async `same_io_entry` from an
// unawaitable match guard (E0308: expected bool, found future). `build_proposed` is a regular
// helper, not a fn-pointer slot, so per R2's O1 it keeps the literal `async` keyword rather
// than staying sync — restructured off the match guard so the `.await` has a plain expression
// position to live in.
pub(super) fn build_proposed(entries: &[&'static IoEntry]) -> Result<EntryMap, IoRegistryError> {
    let mut proposed: EntryMap = BTreeMap::new();
    for entry in entries {
        let key = (ArtifactDialect::from(entry.from), ArtifactDialect::from(entry.into));
        if key.0 == ArtifactDialect::from(SQLITE_SNAPSHOT) || key.1 == ArtifactDialect::from(SQLITE_SNAPSHOT) {
            return Err(IoRegistryError::InvalidSnapshotDialect(ArtifactDialect::from(SQLITE_SNAPSHOT)));
        }
        if let Some(existing) = proposed.get(&key) {
            if same_io_entry(existing, entry) {
                continue;
            }
            return Err(IoRegistryError::Duplicate { from: Box::new(key.0), into: Box::new(key.1) });
        }
        proposed.insert(key, entry);
    }
    Ok(proposed)
}

pub(super) fn validate_against(existing: &EntryMap, proposed: &EntryMap) -> Result<(), IoRegistryError> {
    for (key, entry) in proposed {
        if let Some(current) = existing.get(key) {
            if !same_io_entry(current, entry) {
                return Err(IoRegistryError::Duplicate { from: Box::new(key.0.clone()), into: Box::new(key.1.clone()) });
            }
        }
    }
    Ok(())
}

/// 📌️ Registers `entries` atomically under the SAME `semio_framework_schema_registry::assembly::begin()`
/// publication barrier `register_composer_entries` (the OLD mechanism, above) uses, so a
/// plugin's old- and new-mechanism registrations never interleave. A duplicate `(from, into)`
/// key for a genuinely DIFFERENT entry is a typed error and leaves the registry unchanged
/// (preflight via `build_proposed`+`validate_against`, THEN commit — all-or-nothing, proven by
/// `registration_is_all_or_nothing` below); re-registering the identical static entry is
/// idempotent, mirroring `register_composer_entries`.
pub fn io_register(entries: &'static [IoEntry]) -> Result<(), IoRegistryError> {
    let _assembly = semio_framework_schema_registry::assembly::begin().map_err(|_| IoRegistryError::Unavailable)?;
    let proposed = build_proposed(&entries.iter().collect::<Vec<_>>())?;
    let mut registry = io_mechanism_registry().write().map_err(|_| IoRegistryError::Unavailable)?;
    validate_against(&registry, &proposed)?;
    for (key, entry) in proposed {
        registry.entry(key).or_insert(entry);
    }
    Ok(())
}
//#endregion 🔖️Registry

//#region 🔖️Route
/// 🌉️ [`best_io_route`] over one registry's entries.
fn resolve_route(registry: &EntryMap, from: &ArtifactDialect, into: &ArtifactDialect, max_hops: u8) -> IoResult<IoRoute> {
    best_io_route(registry.values().map(|entry| descriptor_of(entry)), from, into, max_hops).map(IoOutcome::clean).ok_or_else(|| {
        IoError::from_value_error(ValueError::new(ValueRefusalKind::UnsupportedOwner, format!("no io route from {} to {} within {} hops", from.to_coordinate(), into.to_coordinate(), max_hops.min(IO_ROUTE_MAX_HOPS))))
    })
}

/// 🌉️ `resolve_route` against the process-wide registry.
pub async fn io_route(from: &ArtifactDialect, into: &ArtifactDialect, max_hops: u8) -> IoResult<IoRoute> {
    if max_hops > 0 {
        let snapshots = native_snapshot_registry().read().map_err(|_| refusal(ValueRefusalKind::InvariantViolated, "native snapshot registry unavailable"))?;
        if let Some(hop) = supplemental_snapshot_entry(&snapshots, from, into) {
            return Ok(IoOutcome::clean(IoRoute { hops: vec![hop], fidelity: IoFidelity::Exact }));
        }
    }
    let registry = io_mechanism_registry().read().map_err(|_| refusal(ValueRefusalKind::InvariantViolated, "io mechanism registry unavailable"))?;
    resolve_route(&registry, from, into, max_hops)
}

fn typed_snapshot_codec<P:semio_os_store_space_history::lifted_serialization::ArtifactSqliteSnapshotHost+'static>(dialect:&ArtifactDialect)->Result<(),IoError>{
    let registry=native_snapshot_registry().read().map_err(|_|refusal(ValueRefusalKind::InvariantViolated,"native snapshot registry unavailable"))?;
    let codec=registry.get(dialect).ok_or_else(||refusal(ValueRefusalKind::UnsupportedOwner,"unregistered typed snapshot dialect"))?;
    let provider=codec.snapshot_sqlite.as_ref().ok_or_else(||refusal(ValueRefusalKind::UnsupportedOwner,"artifact has no semantic SQLite provider"))?;
    if provider.snapshot_type!=Some(std::any::TypeId::of::<P>())||provider.schema!=P::SQLITE_SCHEMA{return Err(refusal(ValueRefusalKind::InvalidValue,"typed snapshot does not own the requested exact dialect"))}Ok(())
}

struct TypedSnapshotExportFrame{metadata:SnapshotMetadataFrame,physical:semio_framework_io_sqlite_snapshot_physical::PhysicalExportFrame,validation:Option<IoResult<()>>,result:Option<IoResult<Vec<u8>>>,workspaces:[semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;2]}
impl semio_framework_value::retirement::RetireOwned for TypedSnapshotExportFrame{
    type RetirementCursor=semio_framework_value::retirement_fields_type!(SnapshotMetadataFrame,semio_framework_io_sqlite_snapshot_physical::PhysicalExportFrame,Option<IoResult<()>>,Option<IoResult<Vec<u8>>>,[semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;2]);
    fn retirement_seed(self)->Self::RetirementCursor{let Self{metadata,physical,validation,result,workspaces}=self;semio_framework_value::retirement_fields_seed!(metadata,physical,validation,result,workspaces)}
    fn retirement_birth_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self::RetirementCursor>())}
    fn controlled_retirement_supported()->bool{SnapshotMetadataFrame::controlled_retirement_supported()&&semio_framework_io_sqlite_snapshot_physical::PhysicalExportFrame::controlled_retirement_supported()&&<IoResult<()>>::controlled_retirement_supported()&&<IoResult<Vec<u8>>>::controlled_retirement_supported()&&<semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient>::controlled_retirement_supported()}
}
impl TypedSnapshotExportFrame{fn new()->Self{Self{metadata:SnapshotMetadataFrame::new(),physical:semio_framework_io_sqlite_snapshot_physical::PhysicalExportFrame::new(),validation:None,result:None,workspaces:std::array::from_fn(|_|semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient::new())}}}
struct TypedSnapshotImportFrame<P:semio_framework_value::retirement::RetireOwned>{metadata:SnapshotMetadataFrame,physical:semio_framework_io_sqlite_snapshot_physical::PhysicalImportFrame,snapshot:Option<P>,validation:Option<IoResult<()>>,result:Option<IoResult<P>>,workspaces:[semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;2]}
impl<P:semio_framework_value::retirement::RetireOwned> semio_framework_value::retirement::RetireOwned for TypedSnapshotImportFrame<P>{
    type RetirementCursor=semio_framework_value::retirement_fields_type!(SnapshotMetadataFrame,semio_framework_io_sqlite_snapshot_physical::PhysicalImportFrame,Option<P>,Option<IoResult<()>>,Option<IoResult<P>>,[semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;2]);
    fn retirement_seed(self)->Self::RetirementCursor{let Self{metadata,physical,snapshot,validation,result,workspaces}=self;semio_framework_value::retirement_fields_seed!(metadata,physical,snapshot,validation,result,workspaces)}
    fn retirement_birth_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self::RetirementCursor>())}
    fn controlled_retirement_supported()->bool{SnapshotMetadataFrame::controlled_retirement_supported()&&semio_framework_io_sqlite_snapshot_physical::PhysicalImportFrame::controlled_retirement_supported()&&P::controlled_retirement_supported()&&<IoResult<()>>::controlled_retirement_supported()&&<IoResult<P>>::controlled_retirement_supported()&&<semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient>::controlled_retirement_supported()}
}
impl<P:semio_framework_value::retirement::RetireOwned> TypedSnapshotImportFrame<P>{fn new()->Self{Self{metadata:SnapshotMetadataFrame::new(),physical:semio_framework_io_sqlite_snapshot_physical::PhysicalImportFrame::new(),snapshot:None,validation:None,result:None,workspaces:std::array::from_fn(|_|semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient::new())}}}

fn typed_file_validation(slot:&mut Option<IoResult<()>>)->Result<(),IoError>{
    match slot.as_ref().unwrap(){Err(_)=>Err(slot.take().unwrap().unwrap_err()),Ok(outcome)if outcome.diagnostics.iter().any(|diagnostic|matches!(diagnostic.severity,semio_framework_diagnostic::Severity::Error|semio_framework_diagnostic::Severity::Fatal))=>Err(IoError{cause:ValueError::literal(ValueRefusalKind::InvalidValue,"owned snapshot violates its requested subset").into(),diagnostics:slot.take().unwrap().unwrap().diagnostics}),Ok(_)=>Ok(())}
}
macro_rules! metered_port{
    ($meter:ident,$native:ident,$control:ident,$direction:ident,|$port:ident|$operation:expr)=>{{
        let before=$native.native().actual_work();
        let mut wallet=semio_framework_io_control::NativeSnapshotBodyWallet::new($native.remaining_grant());
        let result=(||->Result<_,ValueError>{let mut $port=semio_framework_io_sqlite_snapshot::artifact::receiving::Port{control:&mut *$control,native:semio_framework_io_sqlite_snapshot::artifact::receiving::Direction::$direction($native.native()),body:&mut wallet};$operation})();
        let work=$native.native().actual_work().checked_sub(before).expect("native work remains cumulative");
        let progress=$native.record_progress(wallet.progress());
        let taken=$meter.take(semio_framework_value::RetainedWorkOutcome{result,work});
        progress?;taken
    }};
}
macro_rules! typed_file_work{
    ($meter:ident,$native:ident,$control:ident,$direction:ident,$bytes:expr)=>{metered_port!($meter,$native,$control,$direction,|port|port.work(1,$bytes))};
}
macro_rules! metered{
    ($meter:ident,$native:ident,$operation:expr)=>{{
        let before=$native.native().actual_work();
        let result=$operation;
        let work=$native.native().actual_work().checked_sub(before).expect("native work remains cumulative");
        $meter.take(semio_framework_value::RetainedWorkOutcome{result,work})
    }};
}

fn settled_failure(settlement:&TypedFileSettlement<'_,'_>,owned:usize,error:semio_framework_io_control::NativeSnapshotFailure)->IoError{
    match settlement.settle(owned){Err(cause)=>IoError::from_value_error(cause),Ok(())=>match settlement.cause.borrow_mut().take(){Some(cause)=>IoError::from_value_error(cause),None=>IoError::from_native_snapshot_failure(error)}}
}
macro_rules! movement{
    ($name:ident,$owner:ident)=>{
        fn $name(owner:&mut semio_framework_io_control::$owner<'_,'_>,marker:&mut semio_framework_io_control::NativeSnapshotEffectProgress,failure:&mut Option<semio_framework_io_control::NativeSnapshotFailure>,bytes:usize,effect:impl FnOnce())->semio_framework_value::RetainedWorkOutcome<(),semio_framework_io_control::NativeSnapshotFailure>{
            let mut effect=Some(effect);
            let mut turn=owner.effect(semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()},marker,failure,&mut |performed,physical|{*performed=true;if let Some(effect)=effect.take(){effect()}*physical=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};Ok(())});
            if turn.result.is_ok(){if let Err(error)=marker.reset_completed(){turn.result=Err(error.into())}}
            turn
        }
    };
}
movement!(decode_move,NativeSnapshotDecodeOwner);
movement!(encode_move,NativeSnapshotEncodeOwner);

/// 📤️ Exports every complete snapshot field through the supplied original SQL and native receiving authorities.
pub async fn io_export_sqlite_snapshot<P:semio_os_store_space_history::lifted_serialization::ArtifactSqliteSnapshotHost+semio_framework_value::retirement::RetireOwned+'static>(dialect:&ArtifactDialect,snapshot:&P,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,native:&mut semio_framework_io_control::NativeSnapshotDecodeOwner<'_,'_>)->IoResult<Vec<u8>>{
    export_sqlite_snapshot_receiving(dialect,snapshot,encoding,control,native)
}

/// 🧱️ Shares the original complete file producer with synchronous registered snapshot callbacks.
pub(crate) fn export_sqlite_snapshot_receiving<P:semio_os_store_space_history::lifted_serialization::ArtifactSqliteSnapshotHost+semio_framework_value::retirement::RetireOwned+'static>(dialect:&ArtifactDialect,snapshot:&P,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,native:&mut semio_framework_io_control::NativeSnapshotDecodeOwner<'_,'_>)->IoResult<Vec<u8>>{
    let result=(||{
        typed_snapshot_codec::<P>(dialect)?;native.native().checkpoint().map_err(IoError::from_value_error)?;
        let before=native.native().owned_bytes();let maximum=before.checked_add(control.allocation_remaining_bytes()).ok_or_else(||refusal(ValueRefusalKind::OwnershipLimit,"typed snapshot original SQL ceiling overflow"))?;
        let settlement=TypedFileSettlement::new(control,before,SqliteSnapshotPhase::WritePages);
        let mut observer=|event:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|settlement.observe(event.owned_bytes,event.completed,event.total);
        let mut produced:Option<IoResult<Vec<u8>>>=None;
        let received=native.scoped_native(maximum,&mut observer,|native|native.receive_nested::<TypedSnapshotExportFrame,IoResult<Vec<u8>>,semio_framework_io_control::NativeSnapshotFailure>(&mut produced,&mut |slot,result,marker,failure,native|semio_framework_io_control::native_snapshot_turn(|meter|{
            let mut borrowed=settlement.control.borrow_mut();let control=&mut **borrowed;
            if slot.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"typed snapshot export frame slot must be empty").into())}
            meter.take(decode_move(native,marker,failure,size_of::<TypedSnapshotExportFrame>(),||*slot=Some(TypedSnapshotExportFrame::new())))?;let frame=slot.as_mut().unwrap();
            frame.result=Some((||{
                control.checkpoint(SqliteSnapshotPhase::ProjectSnapshot,0,0).map_err(IoError::from_value_error)?;
                meter.take(staged(control,&mut frame.workspaces[0],native,&mut |control,native|{let mut out=None;let turn=snapshot.to_sqlite_database_receiving(control,native,&mut out);settle(turn,out,&mut frame.metadata.database)}))?;
                metered!(meter,native,validate_snapshot_schema_decoding(frame.metadata.database.as_ref().unwrap(),P::SQLITE_SCHEMA,control,native))?;
                typed_file_work!(meter,native,control,Decode,size_of::<IoResult<()>>())?;
                meter.take(staged(control,&mut frame.workspaces[1],native,&mut |control,native|{let mut out=None;let turn=snapshot.validate_sqlite_snapshot_subset_decoding(dialect,frame.metadata.database.as_ref().unwrap(),control,native,&mut out);settle(turn,out,&mut frame.validation)}))?;
                typed_file_validation(&mut frame.validation)?;
                attach_metadata_decoding(&mut frame.metadata,dialect,encoding,control,native,meter)?;
                metered_port!(meter,native,control,Decode,|port|semio_framework_io_sqlite_snapshot_physical::export_sqlite_database_receiving_into(frame.metadata.database.as_ref().unwrap(),&mut frame.physical,&mut port))?;
                typed_file_work!(meter,native,control,Decode,size_of::<Vec<u8>>()+size_of::<Vec<Diagnostic>>())?;
                Ok(IoOutcome{value:std::mem::take(&mut frame.physical.output),diagnostics:frame.validation.take().unwrap().unwrap().diagnostics})
            })());
            let owned=native.native().owned_bytes();drop(borrowed);settlement.finish_body(owned)?;
            meter.take(decode_move(native,marker,failure,size_of::<IoResult<Vec<u8>>>(),||*result=frame.result.take()))?;Ok(())
        })));
        let owned=native.native().owned_bytes();
        match received.result{Ok(())=>produced.take().ok_or_else(||refusal(ValueRefusalKind::InvariantViolated,"typed snapshot export produced no result"))?,Err(error)=>Err(settled_failure(&settlement,owned,error))}
    })();result.map_err(|mut error|{error.cause=error.cause.with_retained_progress(native.progress());error})
}

/// 📥️ Imports every complete snapshot field while keeping parser, metadata and typed reconstruction under the original recipient.
pub async fn io_import_sqlite_snapshot<P:semio_os_store_space_history::lifted_serialization::ArtifactSqliteSnapshotHost+semio_framework_value::retirement::RetireOwned+'static>(dialect:&ArtifactDialect,bytes:&[u8],control:&mut SqliteSnapshotControl<'_>,native:&mut semio_framework_io_control::NativeSnapshotEncodeOwner<'_,'_>)->IoResult<P>{
    import_sqlite_snapshot_receiving(dialect,bytes,control,native)
}

/// 🧩️ Keeps the complete typed import and original publication boundary shared by every caller.
pub(crate) fn import_sqlite_snapshot_receiving<P:semio_os_store_space_history::lifted_serialization::ArtifactSqliteSnapshotHost+semio_framework_value::retirement::RetireOwned+'static>(dialect:&ArtifactDialect,bytes:&[u8],control:&mut SqliteSnapshotControl<'_>,native:&mut semio_framework_io_control::NativeSnapshotEncodeOwner<'_,'_>)->IoResult<P>{
    let result=(||{
        typed_snapshot_codec::<P>(dialect)?;native.native().checkpoint().map_err(IoError::from_value_error)?;
        let before=native.native().owned_bytes();let maximum=before.checked_add(control.allocation_remaining_bytes()).ok_or_else(||refusal(ValueRefusalKind::OwnershipLimit,"typed snapshot original SQL ceiling overflow"))?;
        let settlement=TypedFileSettlement::new(control,before,SqliteSnapshotPhase::ReconstructSnapshot);
        let mut observer=|event:semio_framework_value::native_encoding::NativeEncodeProgress|settlement.observe(event.owned_bytes,event.completed,event.total);
        let mut produced:Option<IoResult<P>>=None;
        let received=native.scoped_native(maximum,&mut observer,|native|native.receive_nested::<TypedSnapshotImportFrame<P>,IoResult<P>,semio_framework_io_control::NativeSnapshotFailure>(&mut produced,&mut |slot,result,marker,failure,native|semio_framework_io_control::native_snapshot_turn(|meter|{
            let mut borrowed=settlement.control.borrow_mut();let control=&mut **borrowed;
            if slot.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"typed snapshot import frame slot must be empty").into())}
            meter.take(encode_move(native,marker,failure,size_of::<TypedSnapshotImportFrame<P>>(),||*slot=Some(TypedSnapshotImportFrame::new())))?;let frame=slot.as_mut().unwrap();
            frame.result=Some((||{
                metered_port!(meter,native,control,Encode,|port|semio_framework_io_sqlite_snapshot_physical::import_sqlite_database_receiving_into(bytes,&mut frame.physical,&mut port))?;
                typed_file_work!(meter,native,control,Encode,size_of::<SqliteDatabase>())?;
                frame.metadata.database=Some(std::mem::replace(&mut frame.physical.database,SqliteDatabase{tables:Vec::new()}));
                metered!(meter,native,take_metadata_encoding(&mut frame.metadata,control,native))?;
                if frame.metadata.dialect.as_ref().unwrap()!=dialect{return Err(refusal(ValueRefusalKind::InvalidValue,"typed SQLite snapshot dialect does not match requested dialect"))}
                metered!(meter,native,validate_snapshot_schema_encoding(frame.metadata.database.as_ref().unwrap(),P::SQLITE_SCHEMA,control,native))?;
                control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,0,0).map_err(IoError::from_value_error)?;
                typed_file_work!(meter,native,control,Encode,size_of::<Option<P>>())?;
                meter.take(staged(control,&mut frame.workspaces[0],native,&mut |control,native|{let mut out=None;let turn=P::from_sqlite_database_receiving(frame.metadata.database.as_ref().unwrap(),control,native,&mut out);settle(turn,out,&mut frame.snapshot)}))?;
                typed_file_work!(meter,native,control,Encode,size_of::<IoResult<()>>())?;
                meter.take(staged(control,&mut frame.workspaces[1],native,&mut |control,native|{let mut out=None;let turn=frame.snapshot.as_ref().unwrap().validate_sqlite_snapshot_subset_encoding(dialect,frame.metadata.database.as_ref().unwrap(),control,native,&mut out);settle(turn,out,&mut frame.validation)}))?;
                typed_file_validation(&mut frame.validation)?;
                typed_file_work!(meter,native,control,Encode,size_of::<P>()+size_of::<Vec<Diagnostic>>())?;
                Ok(IoOutcome{value:frame.snapshot.take().unwrap(),diagnostics:frame.validation.take().unwrap().unwrap().diagnostics})
            })());
            let owned=native.native().owned_bytes();drop(borrowed);settlement.finish_body(owned)?;
            meter.take(encode_move(native,marker,failure,size_of::<IoResult<P>>(),||*result=frame.result.take()))?;Ok(())
        })));
        let owned=native.native().owned_bytes();
        match received.result{Ok(())=>produced.take().ok_or_else(||refusal(ValueRefusalKind::InvariantViolated,"typed snapshot import produced no result"))?,Err(error)=>Err(settled_failure(&settlement,owned,error))}
    })();result.map_err(|mut error|{error.cause=error.cause.with_retained_progress(native.progress());error})
}

/// 🫳️ Exports the exact captured Store root through its registered complete snapshot type.
pub fn export_snapshot_file_read<P:semio_os_store_space_history::lifted_serialization::ArtifactSqliteSnapshotHost+semio_framework_value::retirement::RetireOwned+Sync>(dialect:&ArtifactDialect,read:&semio_os_store_read::ErasedSnapshotRead,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,native:&mut semio_framework_io_control::NativeSnapshotDecodeOwner<'_,'_>)->IoResult<Vec<u8>>{
    let result=read.get::<P>().ok_or_else(||refusal(ValueRefusalKind::InvalidValue,"captured snapshot has the wrong registered type")).and_then(|snapshot|export_sqlite_snapshot_receiving(dialect,snapshot,encoding,control,native));
    result.map_err(|mut error|{error.cause=error.cause.with_retained_progress(native.progress());error})
}

/// 🪑️ Publishes a complete reconstructed snapshot into the caller's prevalidated empty typed slot.
pub fn import_snapshot_file_into<P:semio_os_store_space_history::lifted_serialization::ArtifactSqliteSnapshotHost+semio_framework_value::retirement::RetireOwned>(dialect:&ArtifactDialect,bytes:&[u8],destination:&mut(dyn std::any::Any+Send),control:&mut SqliteSnapshotControl<'_>,native:&mut semio_framework_io_control::NativeSnapshotEncodeOwner<'_,'_>)->IoResult<()>{
    let result=(||{
        typed_snapshot_codec::<P>(dialect)?;
        let destination=destination.downcast_mut::<Option<P>>().ok_or_else(||refusal(ValueRefusalKind::InvalidValue,"snapshot file destination has the wrong registered type"))?;
        if destination.is_some(){return Err(refusal(ValueRefusalKind::InvalidValue,"snapshot file destination must be empty"))}
        let mut body=semio_framework_io_control::NativeSnapshotBodyWallet::new(native.remaining_grant());let payment=(||{let mut port=semio_framework_io_sqlite_snapshot::artifact::receiving::Port{control,native:semio_framework_io_sqlite_snapshot::artifact::receiving::Direction::Encode(native.native()),body:&mut body};port.work(2,size_of::<Option<P>>())?;port.work(2,size_of::<Vec<Diagnostic>>())?;port.work(2,size_of::<IoOutcome<()>>())?;Ok::<(),ValueError>(())})();native.record_progress(body.progress()).map_err(IoError::from_value_error)?;payment.map_err(IoError::from_value_error)?;
        let IoOutcome{value,diagnostics}=import_sqlite_snapshot_receiving::<P>(dialect,bytes,control,native)?;
        *destination=Some(value);Ok(IoOutcome{value:(),diagnostics})
    })();result.map_err(|mut error|{error.cause=error.cause.with_retained_progress(native.progress());error})
}

fn snapshot_file_callbacks(dialect:&ArtifactDialect)->Result<(Option<semio_os_store_text_io::ArtifactSqliteSnapshotExportFile>,Option<semio_os_store_text_io::ArtifactSqliteSnapshotImportFile>),IoError>{
    let registry=native_snapshot_registry().read().map_err(|_|refusal(ValueRefusalKind::InvariantViolated,"native snapshot registry unavailable"))?;
    let codec=registry.get(dialect).ok_or_else(||refusal(ValueRefusalKind::UnsupportedOwner,"unregistered typed snapshot dialect"))?;
    let provider=codec.snapshot_sqlite.as_ref().ok_or_else(||refusal(ValueRefusalKind::UnsupportedOwner,"artifact has no complete snapshot file capability"))?;
    if codec.native_identity.snapshot_type().is_none()||provider.snapshot_type.is_none(){return Err(refusal(ValueRefusalKind::UnsupportedOwner,"artifact has no complete snapshot file capability"))}
    if codec.native_identity.snapshot_type()!=provider.snapshot_type{return Err(refusal(ValueRefusalKind::InvalidValue,"complete snapshot provider identity differs"))}Ok((provider.export_file,provider.import_file))
}

/// 🌐️ Exports every complete field from a caller-owned captured read using the global IO registry.
pub async fn io_export_sqlite_snapshot_read(dialect:&ArtifactDialect,read:&semio_os_store_read::ErasedSnapshotRead,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,native:&mut semio_framework_io_control::NativeSnapshotDecodeOwner<'_,'_>)->IoResult<Vec<u8>>{
    let result=(||{let callback=snapshot_file_callbacks(dialect)?.0.ok_or_else(||refusal(ValueRefusalKind::UnsupportedOwner,"artifact has no complete snapshot file capability"))?;callback(dialect,read,encoding,control,native)})();result.map_err(|mut error|{error.cause=error.cause.with_retained_progress(native.progress());error})
}

/// 📨️ Imports through the registered complete snapshot owner into its actual caller-owned destination.
pub async fn io_import_sqlite_snapshot_into(dialect:&ArtifactDialect,bytes:&[u8],destination:&mut(dyn std::any::Any+Send),control:&mut SqliteSnapshotControl<'_>,native:&mut semio_framework_io_control::NativeSnapshotEncodeOwner<'_,'_>)->IoResult<()>{
    let result=(||{let callback=snapshot_file_callbacks(dialect)?.1.ok_or_else(||refusal(ValueRefusalKind::UnsupportedOwner,"artifact has no complete snapshot file capability"))?;callback(dialect,bytes,destination,control,native)})();result.map_err(|mut error|{error.cause=error.cause.with_retained_progress(native.progress());error})
}

fn validate_snapshot_metadata_receiving(table:&SqliteTable,port:&mut semio_framework_io_sqlite_snapshot::artifact::receiving::Port<'_,'_,'_,semio_framework_io_control::NativeSnapshotBodyWallet>)->Result<SnapshotEncoding,ValueError>{
    use semio_framework_io_sqlite_snapshot::artifact::receiving::validate_declaration;
    let invalid=||ValueError::literal(ValueRefusalKind::InvalidValue,"snapshot SQLite metadata is invalid");let limits=port.control.limits();if limits.max_columns<6||table.name.len().checked_add(table.sql.len()).is_none_or(|bytes|bytes>limits.max_schema_bytes){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot SQLite metadata exceeds original schema ceiling"))}
    validate_declaration(&table.sql,SNAPSHOT_METADATA_SQL,port)?;port.work(1,0)?;if table.name!="semio_snapshot"||table.rows.len()!=1||table.rows[0].rowid!=1{return Err(invalid())}
    let[SqliteValue::Integer(1),SqliteValue::Text(kind),SqliteValue::Text(standard),SqliteValue::Text(subset),SqliteValue::Integer(1),SqliteValue::Text(encoding)]=table.rows[0].values.as_slice()else{return Err(invalid())};
    for(index,text)in[kind,standard,subset].into_iter().enumerate(){if text.is_empty(){return Err(invalid())}let mut copied=0usize;for(position,character)in text.chars().enumerate(){if position%256==0{port.work(1,0)?}if character.is_control()||index==0&&character=='@'||index==2&&character=='/'{return Err(invalid())}copied=copied.checked_add(character.len_utf8()).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot coordinate extent overflow"))?;}port.control.check_value_bytes(copied)?;}
    match encoding.as_str(){"binary"=>Ok(SnapshotEncoding::Binary),"text"=>Ok(SnapshotEncoding::Text),_=>Err(invalid())}
}

fn validate_snapshot_schema_decoding(database:&SqliteDatabase,schema:&str,control:&mut SqliteSnapshotControl<'_>,native:&mut semio_framework_io_control::NativeSnapshotDecodeOwner<'_,'_>)->Result<(),ValueError>{let mut body=semio_framework_io_control::NativeSnapshotBodyWallet::new(native.remaining_grant());let result=semio_framework_io_sqlite_snapshot::artifact::receiving::validate_schema_sql(database,schema,&mut semio_framework_io_sqlite_snapshot::artifact::receiving::Port{control,native:semio_framework_io_sqlite_snapshot::artifact::receiving::Direction::Decode(native.native()),body:&mut body});native.record_progress(body.progress())?;result}
fn validate_snapshot_schema_encoding(database:&SqliteDatabase,schema:&str,control:&mut SqliteSnapshotControl<'_>,native:&mut semio_framework_io_control::NativeSnapshotEncodeOwner<'_,'_>)->Result<(),ValueError>{let mut body=semio_framework_io_control::NativeSnapshotBodyWallet::new(native.remaining_grant());let result=semio_framework_io_sqlite_snapshot::artifact::receiving::validate_schema_sql(database,schema,&mut semio_framework_io_sqlite_snapshot::artifact::receiving::Port{control,native:semio_framework_io_sqlite_snapshot::artifact::receiving::Direction::Encode(native.native()),body:&mut body});native.record_progress(body.progress())?;result}
fn metadata_encoding(table:&SqliteTable,control:&mut SqliteSnapshotControl<'_>,native:&mut semio_framework_io_control::NativeSnapshotEncodeOwner<'_,'_>)->Result<SnapshotEncoding,ValueError>{let mut body=semio_framework_io_control::NativeSnapshotBodyWallet::new(native.remaining_grant());let result=validate_snapshot_metadata_receiving(table,&mut semio_framework_io_sqlite_snapshot::artifact::receiving::Port{control,native:semio_framework_io_sqlite_snapshot::artifact::receiving::Direction::Encode(native.native()),body:&mut body});native.record_progress(body.progress())?;result}

#[derive(semio_framework_value::RetireOwned)]
struct SnapshotMetadataFrame{database:Option<SqliteDatabase>,metadata:Option<SqliteTable>,dialect:Option<ArtifactDialect>,tables:Vec<SqliteTable>}
impl SnapshotMetadataFrame{fn new()->Self{Self{database:None,metadata:None,dialect:None,tables:Vec::new()}}}

#[derive(semio_framework_value::RetireOwned)]
struct SnapshotHopFrame{input:Option<IoPayload>,snapshot:SnapshotMetadataFrame,projected:Option<IoResult<SqliteDatabase>>,reconstructed:Option<IoResult<IoPayload>>,physical_export:Option<semio_framework_io_sqlite_snapshot_physical::PhysicalExportFrame>,physical_import:Option<semio_framework_io_sqlite_snapshot_physical::PhysicalImportFrame>,result:Option<IoResult<IoPayload>>}
impl SnapshotHopFrame{fn new(input:IoPayload)->Self{Self{input:Some(input),snapshot:SnapshotMetadataFrame::new(),projected:None,reconstructed:None,physical_export:None,physical_import:None,result:None}}}

fn attach_metadata_decoding(frame:&mut SnapshotMetadataFrame,dialect:&ArtifactDialect,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,native:&mut semio_framework_io_control::NativeSnapshotDecodeOwner<'_,'_>,meter:&mut semio_framework_io_control::NativeSnapshotWork)->Result<(),semio_framework_io_control::NativeSnapshotFailure>{
    use semio_framework_io_sqlite_snapshot::artifact::receiving::{Port, Direction, Projection, Scalar, row, cell, text_cell, push_row};
    let invalid=||ValueError::literal(ValueRefusalKind::InvalidValue,"snapshot SQLite metadata dialect is invalid");
    metered_port!(meter,native,control,Decode,|port|{let database=frame.database.as_ref().unwrap();let limits=port.control.limits();let count=database.tables.len().checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot metadata table census overflow"))?;if count>limits.max_tables||limits.max_columns<6{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot metadata exceeds original table or column ceiling"))}
        let mut rows=1usize;let mut bytes=16usize.checked_add(dialect.artifact_kind.len()).and_then(|bytes|bytes.checked_add(dialect.standard.len())).and_then(|bytes|bytes.checked_add(dialect.subset.len())).and_then(|bytes|bytes.checked_add(encoding.as_str().len())).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot metadata value extent overflow"))?;
        let mut schema=SNAPSHOT_METADATA_SQL.trim().trim_end_matches(';').len()+"semio_snapshot".len();for table in &database.tables{port.work(1,0)?;if table.name.eq_ignore_ascii_case("semio_snapshot"){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"domain schema cannot claim reserved snapshot metadata"))}schema=schema.checked_add(table.name.len()).and_then(|bytes|bytes.checked_add(table.sql.len())).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot metadata schema extent overflow"))?;for row in &table.rows{port.work(1,0)?;rows=rows.checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot metadata row census overflow"))?;for value in &row.values{port.work(1,0)?;bytes=bytes.checked_add(match value{SqliteValue::Null=>0,SqliteValue::Integer(_)|SqliteValue::Real(_)=>8,SqliteValue::Text(text)=>text.len(),SqliteValue::Blob(bytes)=>bytes.len()}).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot metadata value extent overflow"))?;}}}
        if rows>limits.max_rows{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot metadata exceeds original row ceiling"))}if bytes>limits.max_value_bytes||schema>limits.max_schema_bytes{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot metadata exceeds original value or schema ceiling"))}
        for(index,text)in[&dialect.artifact_kind,&dialect.standard,&dialect.subset].into_iter().enumerate(){if text.is_empty(){return Err(invalid())}for(position,character)in text.chars().enumerate(){if position%256==0{port.work(1,0)?}if character.is_control()||index==0&&character=='@'||index==2&&character=='/'{return Err(invalid())}}}Ok(())})?;
    let metadata_demand=|bytes:usize|semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()};let metadata_progress=|bytes:usize|semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};
    meter.take(native.receive::<Projection,SqliteTable,semio_framework_io_control::NativeSnapshotFailure>(&mut frame.metadata,&mut |slot,result,marker,failure,native,body|semio_framework_io_control::native_snapshot_turn(|meter|{
        let quote=semio_framework_io_control::NativeSnapshotDecodeEffectQuote::decode(body,native,metadata_demand(size_of::<Projection>()))?;
        meter.take(quote.run(marker,failure,&mut |performed,physical|{*slot=Some(Projection::new());*performed=true;*physical=metadata_progress(size_of::<Projection>());Ok(())}))?;marker.reset_completed()?;
        let before=native.actual_work();
        let built=(||->Result<SqliteTable,ValueError>{let projected=slot.as_mut().unwrap();let mut port=Port{control:&mut *control,native:Direction::Decode(&mut *native),body:&mut *body};port.vector(1,&mut projected.database.tables,1)?;port.work(2,size_of::<SqliteTable>())?;projected.database.tables.push(SqliteTable{name:String::new(),sql:String::new(),rows:Vec::new()});let table=&mut projected.database.tables[0];port.text("semio_snapshot",&mut table.name,2)?;port.text(SNAPSHOT_METADATA_SQL.trim().trim_end_matches(';'),&mut table.sql,2)?;port.vector(1,&mut table.rows,2)?;
        row(projected,1,6,&mut port)?;for text in[&dialect.artifact_kind,&dialect.standard,&dialect.subset]{text_cell(projected,text,&mut port)?}cell(projected,Scalar::Integer(1),&mut port)?;text_cell(projected,encoding.as_str(),&mut port)?;push_row(projected,0,&mut port)?;port.work(1,size_of::<SqliteTable>())?;Ok(projected.database.tables.pop().unwrap())})();
        let work=native.actual_work().checked_sub(before).expect("native work remains cumulative");meter.take(semio_framework_value::RetainedWorkOutcome{result:Ok::<(),semio_framework_io_control::NativeSnapshotFailure>(()),work})?;
        let mut table=Some(built?);let quote=semio_framework_io_control::NativeSnapshotDecodeEffectQuote::decode(body,native,metadata_demand(size_of::<SqliteTable>()))?;
        meter.take(quote.run(marker,failure,&mut |performed,physical|{*result=table.take();*performed=true;*physical=metadata_progress(size_of::<SqliteTable>());Ok(())}))?;marker.reset_completed()?;Ok(())
    })))?;
    metered_port!(meter,native,control,Decode,|port|{let database=frame.database.as_mut().unwrap();let count=database.tables.len().checked_add(1).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"snapshot metadata table census overflow"))?;semio_framework_io_sqlite_snapshot::artifact::receiving::relocate_vector(&mut database.tables,&mut frame.tables,count,1,&mut port)?;port.work(1,size_of::<SqliteTable>())?;database.tables.push(frame.metadata.take().unwrap());Ok(())})
}

fn take_metadata_encoding(frame:&mut SnapshotMetadataFrame,control:&mut SqliteSnapshotControl<'_>,native:&mut semio_framework_io_control::NativeSnapshotEncodeOwner<'_,'_>)->Result<SnapshotEncoding,ValueError>{
    let database=frame.database.as_mut().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"snapshot metadata original database is absent"))?;
    let mut body=semio_framework_io_control::NativeSnapshotBodyWallet::new(native.remaining_grant());let found=(||{let mut port=semio_framework_io_sqlite_snapshot::artifact::receiving::Port{control,native:semio_framework_io_sqlite_snapshot::artifact::receiving::Direction::Encode(native.native()),body:&mut body};for(index,table)in database.tables.iter().enumerate(){port.work(1,0)?;if table.name=="semio_snapshot"{return Ok(index)}}Err(ValueError::literal(ValueRefusalKind::InvalidValue,"SQLite file has no semantic snapshot metadata"))})();native.record_progress(body.progress())?;let index=found?;
    let encoding=metadata_encoding(&database.tables[index],control,native)?;let shifted=database.tables.len()-index;let copy=shifted.checked_mul(size_of::<SqliteTable>()).and_then(|copy|copy.checked_add(3*size_of::<SqliteValue>()+size_of::<ArtifactDialect>())).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot metadata transfer extent overflow"))?;
    let moved=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};if !moved.fits(native.remaining_grant()){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"snapshot metadata transfer exceeds original physical grant"))}native.native().checkpoint()?;
    frame.metadata=Some(database.tables.remove(index));let row=&mut frame.metadata.as_mut().unwrap().rows[0];let take=|cell:&mut SqliteValue|match std::mem::replace(cell,SqliteValue::Null){SqliteValue::Text(text)=>text,_=>unreachable!()};frame.dialect=Some(ArtifactDialect{artifact_kind:take(&mut row.values[1]),standard:take(&mut row.values[2]),subset:take(&mut row.values[3])});native.record_progress(moved)?;Ok(encoding)
}

fn run_snapshot_hop(snapshots:&NativeSnapshotMap,hop:&IoEntryDescriptor,input:&mut Option<IoPayload>,native:&mut IoRunControl<'_,'_>,control:&mut SqliteSnapshotControl<'_>)->IoResult<IoPayload>{
    let limits=control.limits();
    if input.is_none(){return Err(IoError::from_value_error(ValueError::literal(ValueRefusalKind::InvariantViolated,"snapshot hop original input is absent")))}
    if is_sqlite_snapshot(&hop.into){
        let mut original=native.snapshot_decode().map_err(IoError::from_value_error)?;
        let before=original.native().owned_bytes();let maximum=before.checked_add(control.allocation_remaining_bytes()).ok_or_else(||refusal(ValueRefusalKind::OwnershipLimit,"snapshot hop original SQL ceiling overflow"))?;
        let settlement=TypedFileSettlement::new(control,before,SqliteSnapshotPhase::WritePages);let mut observer=|event:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|settlement.observe(event.owned_bytes,event.completed,event.total);
        let mut produced:Option<IoResult<IoPayload>>=None;
        let received=original.scoped_native(maximum,&mut observer,|native|native.receive_nested::<SnapshotHopFrame,IoResult<IoPayload>,semio_framework_io_control::NativeSnapshotFailure>(&mut produced,&mut |slot,result,marker,failure,native|semio_framework_io_control::native_snapshot_turn(|meter|{
            let mut borrowed=settlement.control.borrow_mut();let control=&mut **borrowed;
            if slot.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"snapshot hop frame slot must be empty").into())}
            meter.take(decode_move(native,marker,failure,size_of::<SnapshotHopFrame>(),||*slot=input.take().map(SnapshotHopFrame::new)))?;let frame=slot.as_mut().unwrap();
            frame.result=Some((||{
                control.checkpoint(SqliteSnapshotPhase::DecodeNative,0,1).map_err(IoError::from_value_error)?;
                let payload=frame.input.as_ref().unwrap();let size=match payload{IoPayload::Binary(bytes)=>bytes.len(),IoPayload::Text(text)=>text.len()};
                if size>limits.max_file_bytes{return Err(IoError::from_value_error(ValueError::literal(ValueRefusalKind::OwnershipLimit,"native snapshot exceeds SQLite snapshot limits")))}
                let codec=snapshots.get(&hop.from).ok_or_else(||refusal(ValueRefusalKind::UnsupportedOwner,"unregistered native snapshot dialect"))?;
                let provider=codec.snapshot_sqlite.as_ref().ok_or_else(||refusal(ValueRefusalKind::UnsupportedOwner,"artifact has no handwritten semantic SQLite provider"))?;
                meter.take((provider.export)(&codec.schema,&hop.from,payload,&mut frame.projected,control,native))?;
                match frame.projected.as_ref(){Some(Err(_))=>return Err(frame.projected.take().unwrap().unwrap_err()),Some(Ok(_))=>{},None=>return Err(refusal(ValueRefusalKind::InvariantViolated,"snapshot export produced no projection"))}
                typed_file_work!(meter,native,control,Decode,size_of::<Option<SqliteDatabase>>())?;
                let projected=frame.projected.as_mut().unwrap().as_mut().unwrap();frame.snapshot.database=Some(std::mem::replace(&mut projected.value,SqliteDatabase{tables:Vec::new()}));
                let database=frame.snapshot.database.as_mut().unwrap();metered!(meter,native,validate_snapshot_schema_decoding(database,&provider.schema,control,native))?;
                metered_port!(meter,native,control,Decode,|port|semio_framework_io_sqlite_snapshot::artifact::receiving::check_database(database,&mut port))?;
                let encoding=match frame.input.as_ref().unwrap(){IoPayload::Binary(_)=>SnapshotEncoding::Binary,IoPayload::Text(_)=>SnapshotEncoding::Text};
                attach_metadata_decoding(&mut frame.snapshot,&hop.from,encoding,control,native,meter)?;
                typed_file_work!(meter,native,control,Decode,size_of::<semio_framework_io_sqlite_snapshot_physical::PhysicalExportFrame>())?;frame.physical_export=Some(semio_framework_io_sqlite_snapshot_physical::PhysicalExportFrame::new());
                metered_port!(meter,native,control,Decode,|port|semio_framework_io_sqlite_snapshot_physical::export_sqlite_database_receiving_into(frame.snapshot.database.as_ref().unwrap(),frame.physical_export.as_mut().unwrap(),&mut port))?;
                typed_file_work!(meter,native,control,Decode,size_of::<Vec<u8>>()+size_of::<Vec<Diagnostic>>())?;
                Ok(IoOutcome{value:IoPayload::Binary(std::mem::take(&mut frame.physical_export.as_mut().unwrap().output)),diagnostics:frame.projected.take().unwrap().unwrap().diagnostics})
            })());
            let owned=native.native().owned_bytes();drop(borrowed);settlement.finish_body(owned)?;
            meter.take(decode_move(native,marker,failure,size_of::<IoResult<IoPayload>>(),||*result=frame.result.take()))?;Ok(())
        })));
        let owned=original.native().owned_bytes();
        return match received.result{Ok(())=>produced.take().ok_or_else(||refusal(ValueRefusalKind::InvariantViolated,"snapshot hop produced no result"))?,Err(error)=>Err(settled_failure(&settlement,owned,error))};
    }
    let mut original=native.snapshot_encode().map_err(IoError::from_value_error)?;
    let before=original.native().owned_bytes();let maximum=before.checked_add(control.allocation_remaining_bytes()).ok_or_else(||refusal(ValueRefusalKind::OwnershipLimit,"snapshot hop original SQL ceiling overflow"))?;
    let settlement=TypedFileSettlement::new(control,before,SqliteSnapshotPhase::ReconstructSnapshot);let mut observer=|event:semio_framework_value::native_encoding::NativeEncodeProgress|settlement.observe(event.owned_bytes,event.completed,event.total);
    let mut produced:Option<IoResult<IoPayload>>=None;
    let received=original.scoped_native(maximum,&mut observer,|native|native.receive_nested::<SnapshotHopFrame,IoResult<IoPayload>,semio_framework_io_control::NativeSnapshotFailure>(&mut produced,&mut |slot,result,marker,failure,native|semio_framework_io_control::native_snapshot_turn(|meter|{
        let mut borrowed=settlement.control.borrow_mut();let control=&mut **borrowed;
        if slot.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"snapshot hop frame slot must be empty").into())}
        meter.take(encode_move(native,marker,failure,size_of::<SnapshotHopFrame>(),||*slot=input.take().map(SnapshotHopFrame::new)))?;let frame=slot.as_mut().unwrap();
        frame.result=Some((||{
            control.checkpoint(SqliteSnapshotPhase::DecodeNative,0,1).map_err(IoError::from_value_error)?;
            let IoPayload::Binary(bytes)=frame.input.as_ref().unwrap()else{return Err(refusal(ValueRefusalKind::InvalidValue,"SQLite snapshot import requires a binary payload"))};
            typed_file_work!(meter,native,control,Encode,size_of::<semio_framework_io_sqlite_snapshot_physical::PhysicalImportFrame>())?;frame.physical_import=Some(semio_framework_io_sqlite_snapshot_physical::PhysicalImportFrame::new());
            metered_port!(meter,native,control,Encode,|port|semio_framework_io_sqlite_snapshot_physical::import_sqlite_database_receiving_into(bytes,frame.physical_import.as_mut().unwrap(),&mut port))?;
            typed_file_work!(meter,native,control,Encode,size_of::<Option<SqliteDatabase>>())?;
            frame.snapshot.database=Some(std::mem::replace(&mut frame.physical_import.as_mut().unwrap().database,SqliteDatabase{tables:Vec::new()}));
            let encoding=metered!(meter,native,take_metadata_encoding(&mut frame.snapshot,control,native))?;
            if frame.snapshot.dialect.as_ref().unwrap()!=&hop.into{return Err(refusal(ValueRefusalKind::InvalidValue,"semantic SQLite snapshot dialect does not match requested dialect"))}
            let codec=snapshots.get(&hop.into).ok_or_else(||refusal(ValueRefusalKind::UnsupportedOwner,"unregistered native snapshot dialect"))?;
            let provider=codec.snapshot_sqlite.as_ref().ok_or_else(||refusal(ValueRefusalKind::UnsupportedOwner,"artifact has no handwritten semantic SQLite provider"))?;
            metered!(meter,native,validate_snapshot_schema_encoding(frame.snapshot.database.as_ref().unwrap(),&provider.schema,control,native))?;
            meter.take((provider.import)(&codec.schema,&hop.into,&mut frame.snapshot.database,encoding,&mut frame.reconstructed,control,native))?;
            match frame.reconstructed.as_ref(){Some(Err(_))=>return Err(frame.reconstructed.take().unwrap().unwrap_err()),Some(Ok(output))=>{let size=match &output.value{IoPayload::Binary(bytes)=>bytes.len(),IoPayload::Text(text)=>text.len()};if size>limits.max_file_bytes{return Err(refusal(ValueRefusalKind::OwnershipLimit,"reconstructed native snapshot exceeds SQLite snapshot limits"))}},None=>return Err(refusal(ValueRefusalKind::InvariantViolated,"snapshot import produced no reconstruction"))}
            frame.reconstructed.take().unwrap()
        })());
        let owned=native.native().owned_bytes();drop(borrowed);settlement.finish_body(owned)?;
        meter.take(encode_move(native,marker,failure,size_of::<IoResult<IoPayload>>(),||*result=frame.result.take()))?;Ok(())
    })));
    let owned=original.native().owned_bytes();
    match received.result{Ok(())=>produced.take().ok_or_else(||refusal(ValueRefusalKind::InvariantViolated,"snapshot hop produced no result"))?,Err(error)=>Err(settled_failure(&settlement,owned,error))}
}

fn resolve_run(registry: &EntryMap, route: &IoRoute, payload: IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
use semio_framework_artifact_reference::io::text::artifact_reference::{DialectCoordinateText as _};

    let mut current = payload;
    let mut diagnostics = Vec::new();
    for hop in &route.hops {
        let key = (hop.from.clone(), hop.into.clone());
        let entry = registry.get(&key).ok_or_else(|| IoError::from_value_error(ValueError::new(ValueRefusalKind::UnsupportedOwner, format!("io_run: no entry registered for hop {} -> {}", hop.from.to_coordinate(), hop.into.to_coordinate()))))?;
        control.checkpoint().map_err(IoError::from_value_error)?;
        let outcome = (entry.run)(&current, control)?;
        control.checkpoint().map_err(IoError::from_value_error)?;
        current = outcome.value;
        diagnostics.extend(outcome.diagnostics);
    }
    Ok(IoOutcome { value: current, diagnostics })
}

/// 🫴️ Executes the original route under explicit native and SQLite caller authorities.
pub fn io_run_with_snapshot_control(route: &IoRoute, input: &mut Option<IoPayload>, control: &mut IoRunControl<'_, '_>, snapshot: &mut SqliteSnapshotControl<'_>) -> std::future::Ready<IoResult<IoPayload>> {
    std::future::ready((|| {
        control.checkpoint().map_err(IoError::from_value_error)?;
    if route.hops.is_empty() || route.hops.windows(2).any(|pair| pair[0].into != pair[1].from) {
        return Err(refusal(ValueRefusalKind::InvalidValue, "io_run: route must contain connected hops"));
    }
    if route.hops.iter().any(|hop| is_sqlite_snapshot(&hop.from) || is_sqlite_snapshot(&hop.into)) {
        if route.hops.len() != 1 || route.fidelity != IoFidelity::Exact {
            return Err(refusal(ValueRefusalKind::InvalidValue, "io_run: SQLite snapshots are exact endpoint transfers and cannot be intermediate hops"));
        }
        let hop = &route.hops[0];
        let native = if is_sqlite_snapshot(&hop.from) { &hop.into } else { &hop.from };
        let codec = native_snapshot_registry().read().map_err(|_| refusal(ValueRefusalKind::InvariantViolated, "native snapshot registry unavailable"))?.get(native).cloned();
        let snapshots = codec.map(|codec| BTreeMap::from([(native.clone(), codec)])).unwrap_or_default();
        if supplemental_snapshot_entry(&snapshots, &hop.from, &hop.into).as_ref() != Some(hop) {
            return Err(refusal(ValueRefusalKind::InvalidValue, "io_run: inconsistent SQLite snapshot descriptor"));
        }
        return run_snapshot_hop(&snapshots, hop, input, control, snapshot);
    }
    let registry = io_mechanism_registry().read().map_err(|_| refusal(ValueRefusalKind::InvariantViolated, "io mechanism registry unavailable"))?.clone();
    resolve_run(&registry, route, input.take().ok_or_else(||refusal(ValueRefusalKind::InvariantViolated,"IO route original input is absent"))?, control)
    })())
}
//#endregion 🔖️Route

//#region 🔖️Identify
async fn resolve_identify(registry: &EntryMap, payload: &IoPayload) -> Vec<(ArtifactDialect, Confidence)> {
    let mut best: BTreeMap<String, (ArtifactDialect, Confidence)> = BTreeMap::new();
    for (carrier, payload) in payload.carriers() {
        let carrier = ArtifactDialect::from(carrier);
        for entry in registry.values().filter(|entry| ArtifactDialect::from(entry.from) == carrier) {
            let confidence = entry.sniff.map_or(Confidence::None, |sniff| sniff(&payload));
            if confidence == Confidence::None {
                continue;
            }
            let into = ArtifactDialect::from(entry.into);
            let found = best.entry(into.to_coordinate()).or_insert((into, confidence));
            if confidence.rank() > found.1.rank() {
                found.1 = confidence;
            }
        }
    }
    let mut found: Vec<(ArtifactDialect, Confidence)> = best.into_values().collect();
    found.sort_by_key(|(_, confidence)| std::cmp::Reverse(confidence.rank()));
    found
}

/// 🔍️ Runs `sniff` of every entry of each carrier that may identify `payload` (`IoPayload::carriers`: raw bytes that are UTF-8
/// also ask the text carrier), drops `Confidence::None`, keeps each dialect once at its highest confidence and sorts by
/// confidence (descending) then coordinate (ascending).
pub async fn io_identify(payload: &IoPayload) -> Vec<(ArtifactDialect, Confidence)> {
    io_identify_with_snapshot_control(payload, SqliteDatabaseLimits::default(), &mut |_| true).await.unwrap_or_default()
}

/// 🛑️ Validates semantic SQLite identity under caller-controlled resource and cancellation bounds.
pub async fn io_identify_with_snapshot_control(payload: &IoPayload, limits: SqliteDatabaseLimits, progress: &mut dyn FnMut(SqliteSnapshotProgress) -> bool) -> Result<Vec<(ArtifactDialect, Confidence)>, IoError> {
    if let IoPayload::Binary(bytes) = payload {
        if bytes.starts_with(b"SQLite format 3\0") {
            let mut database = import_sqlite_database(bytes, limits, progress).map_err(IoError::from_value_error)?;
            if take_sqlite_snapshot_metadata(&mut database).is_ok() && !database.tables.is_empty() {
                return Ok(vec![(ArtifactDialect::from(SQLITE_SNAPSHOT), Confidence::High)]);
            }
        }
    }
    let registry = io_mechanism_registry().read().map_err(|_| refusal(ValueRefusalKind::InvariantViolated, "io mechanism registry unavailable"))?.clone();
    Ok(resolve_identify(&registry, payload).await)
}

/// 📇️ Every registered entry, erased to owned descriptors — the WIT `list-io-entries` guest
/// export body and the TS `IoEntryDescriptor[]` mirror both use this shape. Builds the vec with
/// a plain `for` loop rather than `.map(..).collect()` because `descriptor_of` is `async` and a
/// `Iterator::map` closure (std's fixed `FnMut` signature) cannot itself await.
pub fn io_entries() -> Vec<IoEntryDescriptor> {
    match io_mechanism_registry().read() {
        Ok(registry) => {
            let mut descriptors = Vec::with_capacity(registry.len());
            for entry in registry.values() {
                descriptors.push(descriptor_of(entry));
            }
            if let Ok(snapshots) = native_snapshot_registry().read() {
                let sqlite = ArtifactDialect::from(SQLITE_SNAPSHOT);
                for dialect in snapshots.keys() {
                    descriptors.push(snapshot_descriptor(dialect.clone(), sqlite.clone()));
                    descriptors.push(snapshot_descriptor(sqlite.clone(), dialect.clone()));
                }
                descriptors.sort_by(|a, b| (&a.from, &a.into).cmp(&(&b.from, &b.into)));
                descriptors.dedup();
            }
            descriptors
        }
        Err(_) => Vec::new(),
    }
}

/// 🛣️ Every registered entry paired with its native dialect, in registry order — what `describe` lists as a package's IO
/// entries. The synthesized native ↔ sqlite-snapshot hops of [`io_entries`] are generic, not registered entries.
pub fn io_native_entries() -> Vec<(ArtifactDialect, IoEntryDescriptor)> {
    let Ok(registry) = io_mechanism_registry().read() else { return Vec::new() };
    registry
        .values()
        .map(|entry| {
            let native = match entry.direction {
                IoEntryDirection::Export => entry.from,
                IoEntryDirection::Import => entry.into,
            };
            (ArtifactDialect::from(native), descriptor_of(entry))
        })
        .collect()
}
//#endregion 🔖️Identify

//#region 🔖️Constructors
/// 🎹️ Builds an `IoEntry` from a `Serializer<S>` impl for a binary-pack-native `S`. Bounds on
/// `pack::snapshot::ArtifactPack` directly rather than inventing a parallel "native decode" trait —
/// this file already depends on `store::` throughout (e.g. `ArtifactAssemblyRegistryPlan`
/// a few regions up), so this introduces no new dependency. The plugin's own decode function is
/// `S::decode_pack`, resolved by monomorphization of the inner `run` item — never a runtime
/// `fn` pointer parameter threaded through a closure, which `IoEntry.run`'s bare-`fn`-pointer
/// field cannot capture anyway. This is the smallest constructor shape that keeps a plugin from
/// ever hand-writing an `IoEntry` literal while never leaking pack/DSL encoding into its code. A composed head carrier
/// ([`native_carrier`]) hands its owned children to the serializer.
pub fn serializer_entry<S: pack::snapshot::ArtifactPack + pack::snapshot::ArtifactNativeSnapshot, T: Serializer<S>>(own: Dialect) -> IoEntry {
    fn run<S: pack::snapshot::ArtifactPack + pack::snapshot::ArtifactNativeSnapshot, T: Serializer<S>>(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let IoPayload::Binary(bytes) = payload else { return Err(refusal(ValueRefusalKind::InvalidValue, "serializer_entry: expected binary native payload")); };
        control.checkpoint().map_err(IoError::from_value_error)?;
        let (parent, children) = native_carrier(bytes,&mut control.snapshot_decode().map_err(IoError::from_value_error)?)?;
        let value = S::decode_native_snapshot(pack::snapshot::NativeSnapshotInput::Binary(&parent), control.decode().map_err(IoError::from_value_error)?).map_err(IoError::from_value_error)?;
        ::semio_framework_async::poll::resolve_ready(T::serialize(&value, &children, control))
    }
    IoEntry { owned_serializer: T::OWNED_FACTORY, from: own, into: T::INTO, fidelity: T::FIDELITY, direction: IoEntryDirection::Export, sniff: None, run: run::<S, T> }
}

/// 📝️ Runs the exact text-native owner under the original native decoder.
pub fn serializer_entry_text<S: pack::snapshot::ArtifactDsl + pack::snapshot::ArtifactNativeSnapshot, T: Serializer<S>>(own: Dialect) -> IoEntry {
    fn run<S: pack::snapshot::ArtifactDsl + pack::snapshot::ArtifactNativeSnapshot, T: Serializer<S>>(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let (value, children) = match payload {
            IoPayload::Text(text) => (S::decode_native_snapshot(pack::snapshot::NativeSnapshotInput::Text(text), control.decode().map_err(IoError::from_value_error)?).map_err(IoError::from_value_error)?, ArchiveChildren::empty()),
            IoPayload::Binary(bytes) if bytes.first() == Some(&semio_os_channel::DOCUMENT_ARCHIVE_VERSION) => {
                let (parent, children) = native_carrier(bytes,&mut control.snapshot_decode().map_err(IoError::from_value_error)?)?;
                let text = std::str::from_utf8(&parent).map_err(|_| refusal(ValueRefusalKind::InvalidValue, "composed parent is not UTF8 DSL text"))?;
                (S::decode_native_snapshot(pack::snapshot::NativeSnapshotInput::Text(text), control.decode().map_err(IoError::from_value_error)?).map_err(IoError::from_value_error)?, children)
            }
            IoPayload::Binary(_) => return Err(refusal(ValueRefusalKind::InvalidValue, "serializer_entry_text: expected text native payload or composed carrier")),
        };
        ::semio_framework_async::poll::resolve_ready(T::serialize(&value, &children, control))
    }
    IoEntry { owned_serializer: T::OWNED_FACTORY, from: own, into: T::INTO, fidelity: T::FIDELITY, direction: IoEntryDirection::Export, sniff: None, run: run::<S, T> }
}

// 🚫️async: E4 fn-pointer slot — `IoEntry.sniff` is a bare `fn` pointer; `Deserializer::sniff`
// stays `async fn` (it has a default body and may be overridden with real decode logic) and
// this thunk resolves it synchronously via `resolve_ready`.
fn deserializer_sniff<S, T: Deserializer<S>>(payload: &IoPayload) -> Confidence {
    ::semio_framework_async::poll::resolve_ready(T::sniff(payload))
}

/// 🎹️ Builds an `IoEntry` from a `Deserializer<S>` impl for a binary-pack-native `S`. Runs
/// `T::CONFORMANCE` (D5's `SubsetValidator` replacement) after a successful deserialize,
/// folding its diagnostics into the returned `IoOutcome` — `conformance_runs_after_deserialize`
/// below proves the diagnostics reach the caller.
pub fn deserializer_entry<S: pack::snapshot::ArtifactPack + pack::snapshot::ArtifactNativeSnapshot, T: Deserializer<S>>(own: Dialect) -> IoEntry {
    fn run<S: pack::snapshot::ArtifactPack + pack::snapshot::ArtifactNativeSnapshot, T: Deserializer<S>>(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let outcome = ::semio_framework_async::poll::resolve_ready(T::deserialize(payload, control))?;
        let mut diagnostics = outcome.diagnostics;
        if let Some(conformance) = T::CONFORMANCE {
            diagnostics.extend(conformance(&outcome.value));
        }
        Ok(IoOutcome { value: outcome.value.encode_native_snapshot(pack::snapshot::NativeSnapshotEncoding::Binary, control.encode().map_err(IoError::from_value_error)?).map_err(IoError::from_value_error)?, diagnostics })
    }
    IoEntry { owned_serializer: None, from: T::FROM, into: own, fidelity: T::FIDELITY, direction: IoEntryDirection::Import, sniff: Some(deserializer_sniff::<S, T>), run: run::<S, T> }
}

/// 🎹️ `deserializer_entry`'s twin for a DSL-text-native `S`.
pub fn deserializer_entry_text<S: pack::snapshot::ArtifactDsl + pack::snapshot::ArtifactNativeSnapshot, T: Deserializer<S>>(own: Dialect) -> IoEntry {
    fn run<S: pack::snapshot::ArtifactDsl + pack::snapshot::ArtifactNativeSnapshot, T: Deserializer<S>>(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let outcome = ::semio_framework_async::poll::resolve_ready(T::deserialize(payload, control))?;
        let mut diagnostics = outcome.diagnostics;
        if let Some(conformance) = T::CONFORMANCE {
            diagnostics.extend(conformance(&outcome.value));
        }
        Ok(IoOutcome { value: outcome.value.encode_native_snapshot(pack::snapshot::NativeSnapshotEncoding::Text, control.encode().map_err(IoError::from_value_error)?).map_err(IoError::from_value_error)?, diagnostics })
    }
    IoEntry { owned_serializer: None, from: T::FROM, into: own, fidelity: T::FIDELITY, direction: IoEntryDirection::Import, sniff: Some(deserializer_sniff::<S, T>), run: run::<S, T> }
}
//#endregion 🔖️Constructors

//#region 🔖️Composed
/// 🧸️ One owned child of a composed import: the slot and child id the parent declares, the child's full reference, the document schema
/// its envelope history is stamped with, and the child's own binary native pack.
pub struct ComposedMember {
    pub slot: String,
    pub child_id: String,
    pub reference: semio_framework_artifact_reference::ArtifactRef,
    pub schema: String,
    pub pack: Vec<u8>,
}

impl ComposedMember {
    /// 🫄️ Packs `content` under the run's encode control for the child the parent declares at `slot`.
    pub fn encode<C: pack::snapshot::ArtifactNativeSnapshot>(slot: &str, child_id: &str, reference: &semio_framework_artifact_reference::ArtifactRef, schema: &str, content: &C, control: &mut IoRunControl<'_, '_>) -> Result<Self, IoError> {
        let encoded = content.encode_native_snapshot(pack::snapshot::NativeSnapshotEncoding::Binary, control.encode().map_err(IoError::from_value_error)?).map_err(IoError::from_value_error)?;
        let IoPayload::Binary(pack) = encoded else { return Err(refusal(ValueRefusalKind::InvariantViolated, "a binary member encoding produced text")) };
        Ok(Self { slot: slot.into(), child_id: child_id.into(), reference: reference.clone(), schema: schema.into(), pack })
    }
}

/// 🧩️ The value a composed import yields: the parent document's id, its snapshot and one member for every child that snapshot declares.
pub struct ComposedSnapshot<S> {
    pub parent_id: String,
    pub parent: S,
    pub members: Vec<ComposedMember>,
}

/// 🎹️ [`Deserializer`]'s twin for a composed native: the content of the owned children is returned beside the parent.
pub trait ComposedDeserializer<S> {
    const FROM: Dialect;
    /// 🪪️ The native dialect: the owner every member envelope is stamped with (a bare `fn` row cannot capture a runtime argument).
    const INTO: Dialect;
    const FIDELITY: IoFidelity;
    const CONFORMANCE: Option<fn(&S) -> Vec<Diagnostic>> = None;
    fn sniff(_payload: &IoPayload) -> impl std::future::Future<Output = Confidence> + Send {
        std::future::ready(Confidence::None)
    }
    fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoResult<ComposedSnapshot<S>>>;
}

#[derive(Default)]
struct DeclaredChildren<'a>(BTreeMap<(&'a str, &'a str), semio_framework_schema_composition::ChildRefFields<'a>>);

impl<'a> semio_framework_schema_composition::ChildRefVisitor<'a> for DeclaredChildren<'a> {
    type Error = std::convert::Infallible;
    fn step(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
    fn child(&mut self, slot: &'static str, fields: semio_framework_schema_composition::ChildRefFields<'a>) -> Result<(), Self::Error> {
        self.0.insert((slot, fields.child_id), fields);
        Ok(())
    }
}

/// 🗃️ Frames a composed value as the head carrier [`native_carrier`] reads (parent pack, empty parent history, one genesis envelope
/// per member), or as the plain parent pack when it owns no child. Members must be exactly the children the parent declares.
fn composed_payload<S: pack::snapshot::ArtifactNativeSnapshot + semio_framework_schema_composition::ArtifactCompositionFields>(own: Dialect, value: &ComposedSnapshot<S>, control: &mut IoRunControl<'_, '_>) -> Result<Vec<u8>, IoError> {
    let mut declared = DeclaredChildren::default();
    let Ok(()) = value.parent.visit_child_refs(&mut declared);
    let mut supplied = std::collections::BTreeSet::new();
    for member in &value.members {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let fields = declared.0.get(&(member.slot.as_str(), member.child_id.as_str())).ok_or_else(|| refusal(ValueRefusalKind::InvalidValue, "composed import supplies a member its parent does not declare"))?;
        let dialect = &member.reference.dialect;
        if (fields.artifact_id, fields.artifact_kind, fields.standard, fields.subset) != (member.reference.artifact_id.as_str(), dialect.artifact_kind.as_str(), dialect.standard.as_str(), dialect.subset.as_str()) {
            return Err(refusal(ValueRefusalKind::InvalidValue, "composed import member reference differs from the declared child"));
        }
        if !supplied.insert((member.slot.as_str(), member.child_id.as_str())) {
            return Err(refusal(ValueRefusalKind::InvalidValue, "composed import supplies one member twice"));
        }
    }
    if supplied.len() != declared.0.len() {
        return Err(refusal(ValueRefusalKind::InvalidValue, "composed import is missing a declared member"));
    }
    let encoded = value.parent.encode_native_snapshot(pack::snapshot::NativeSnapshotEncoding::Binary, control.encode().map_err(IoError::from_value_error)?).map_err(IoError::from_value_error)?;
    let IoPayload::Binary(parent_pack) = encoded else { return Err(refusal(ValueRefusalKind::InvariantViolated, "a binary parent encoding produced text")) };
    if value.members.is_empty() {
        return Ok(parent_pack);
    }
    if value.parent_id.is_empty() {
        return Err(refusal(ValueRefusalKind::InvalidValue, "composed import requires the parent document id"));
    }
    let parent = semio_framework_artifact_reference::ArtifactRef { artifact_id: value.parent_id.clone(), dialect: ArtifactDialect::from(own) };
    let archived = |reference: &semio_framework_artifact_reference::ArtifactRef| semio_os_channel::DocumentArchiveArtifactRef { artifact_id: reference.artifact_id.clone(), artifact_kind: reference.dialect.artifact_kind.clone(), standard: reference.dialect.standard.clone(), subset: reference.dialect.subset.clone() };
    let mut members = control.encode().map_err(IoError::from_value_error)?.allocate_vec(value.members.len()).map_err(IoError::from_value_error)?;
    let mut total = parent_pack.len();
    for (ordinal, member) in value.members.iter().enumerate() {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let owner = semio_os_store_envelope::owner::OwnerRef { parent: parent.clone(), slot: member.slot.clone(), child_id: member.child_id.clone() };
        let envelope_pack = ::semio_framework_async::poll::resolve_ready(semio_os_store_text_io::text_format::genesis_member_envelope_pack(&member.schema, &member.reference, &owner, &member.pack))
            .map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, error.to_string())))?;
        control.encode().map_err(IoError::from_value_error)?.charge(envelope_pack.len()).map_err(IoError::from_value_error)?;
        total = total.saturating_add(envelope_pack.len());
        let ordinal = u32::try_from(ordinal).map_err(|_| refusal(ValueRefusalKind::OwnershipLimit, "composed import has too many members"))?;
        members.push(semio_os_channel::OwnedDocumentMemberPackEntry { ordinal, reference: archived(&member.reference), owner: semio_os_channel::DocumentArchiveOwnerRef { parent: archived(&parent), slot: member.slot.clone(), child_id: member.child_id.clone() }, envelope_pack });
    }
    control.encode().map_err(IoError::from_value_error)?.charge(total).map_err(IoError::from_value_error)?;
    semio_os_channel::encode_document_archive_bytes(&semio_os_channel::DocumentArchivePack { parent_pack, parent_spr: Vec::new(), members })
        .map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::OwnershipLimit, error.to_string())))
}

// 🚫️async: E4 fn-pointer slot — see `deserializer_sniff`.
fn composed_sniff<S, T: ComposedDeserializer<S>>(payload: &IoPayload) -> Confidence {
    ::semio_framework_async::poll::resolve_ready(T::sniff(payload))
}

/// 🎹️ [`deserializer_entry`] for a composed, binary-pack-native `S`: the row emits the composed head carrier (see `composed_payload`),
/// or the plain pack of a parent without children, and runs `T::CONFORMANCE` over the parent.
pub fn deserializer_entry_composed<S: pack::snapshot::ArtifactPack + pack::snapshot::ArtifactNativeSnapshot + semio_framework_schema_composition::ArtifactCompositionFields, T: ComposedDeserializer<S>>() -> IoEntry {
    fn run<S: pack::snapshot::ArtifactPack + pack::snapshot::ArtifactNativeSnapshot + semio_framework_schema_composition::ArtifactCompositionFields, T: ComposedDeserializer<S>>(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let outcome = ::semio_framework_async::poll::resolve_ready(T::deserialize(payload, control))?;
        let mut diagnostics = outcome.diagnostics;
        if let Some(conformance) = T::CONFORMANCE {
            diagnostics.extend(conformance(&outcome.value.parent));
        }
        Ok(IoOutcome { value: IoPayload::Binary(composed_payload(T::INTO, &outcome.value, control)?), diagnostics })
    }
    IoEntry { owned_serializer: None, from: T::FROM, into: T::INTO, fidelity: T::FIDELITY, direction: IoEntryDirection::Import, sniff: Some(composed_sniff::<S, T>), run: run::<S, T> }
}
/// 📨️ Opens a payload an import route produced on a native dialect as the new document `document_id` with history `parent_spr`:
/// the head carrier of a composed artifact keeps its members, rebound to that document (the importer names its parent before the
/// document exists, and a load drops the members of any other parent); every other payload is the parent pack alone.
pub async fn open_imported_document(payload: Vec<u8>, document_id: &str, parent_spr: Vec<u8>) -> Result<semio_os_channel::DocumentArchivePack, IoError> {
    if payload.first() != Some(&semio_os_channel::DOCUMENT_ARCHIVE_VERSION) {
        return Ok(semio_os_channel::DocumentArchivePack { parent_pack: payload, parent_spr, members: Vec::new() });
    }
    let malformed = |error: String| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, error));
    let mut archive = semio_os_channel::decode_document_archive_bytes(&payload).await.map_err(|error| malformed(error.to_string()))?;
    let members: std::collections::BTreeSet<String> = archive.members.iter().map(|member| member.reference.artifact_id.clone()).collect();
    for member in archive.members.iter_mut().filter(|member| !members.contains(&member.owner.parent.artifact_id)) {
        member.owner.parent.artifact_id = document_id.to_string();
        let parent = &member.owner.parent;
        let parent = semio_framework_artifact_reference::ArtifactRef { artifact_id: parent.artifact_id.clone(), dialect: ArtifactDialect { artifact_kind: parent.artifact_kind.clone(), standard: parent.standard.clone(), subset: parent.subset.clone() } };
        member.envelope_pack = semio_os_store_text_io::text_format::rebind_member_envelope_pack(&member.envelope_pack, &parent).await.map_err(|error| malformed(error.to_string()))?;
    }
    archive.parent_spr = parent_spr;
    Ok(archive)
}
//#endregion 🔖️Composed

//#region 🔖️Laws
#[cfg(test)]
include!("../🧪️tests/🔬️io-mechanism-laws/🦀️.rs");
//#endregion 🔖️Laws
