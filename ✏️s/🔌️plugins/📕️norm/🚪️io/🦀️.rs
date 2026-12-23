//! 🚪️ One typed conversion of every norm artifact to and from the semio hubs: `value` (both directions, exact or refused), `table` and `document` (export, one row per input with its declared unit).

extern crate semio_os_kernel as store;

use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_value::{FromValue, ToValue, ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, ArchiveChildren, Deserializer, IoEntry, IoRunControl, Serializer};
use semio_os_kernel::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_s_artifact_stdio_semio_document::schema::snapshot::SemioDocumentSnapshot;
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableSnapshot;
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValueSnapshot;
use semio_s_plugin_norm_compliance::NormArtifactRecord;

extern crate semio_s_artifact_stdio_semio_table as _;
extern crate semio_s_artifact_stdio_semio_value as _;

#[path = "🔢️value/🦀️.rs"]
pub mod value;
#[path = "🗃️rows/🦀️.rs"]
pub mod rows;
#[path = "🧊️mesh/🦀️.rs"]
pub mod mesh;

/// 🧬️ Everything a norm snapshot offers the shared conversion.
pub trait NormSnapshot: NormArtifactRecord + pack::snapshot::ArtifactPack + pack::snapshot::ArtifactNativeSnapshot + ToValue + FromValue {}
impl<S: NormArtifactRecord + pack::snapshot::ArtifactPack + pack::snapshot::ArtifactNativeSnapshot + ToValue + FromValue> NormSnapshot for S {}

/// 🔢️ The semio value hub.
pub const VALUE: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("value") };
/// 📊️ The semio table hub.
pub const TABLE: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("table") };
/// 📑️ The semio document hub.
pub const DOCUMENT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("document") };

/// 🛑️ A refusal that names what could not be carried.
pub fn refusal(message: impl Into<String>) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message.into()))
}

fn packed<T: pack::snapshot::ArtifactPack>(snapshot: &T, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
    control.checkpoint().map_err(IoError::from_value_error)?;
    snapshot.encode_pack_with(&Default::default()).map(|bytes| IoOutcome::clean(IoPayload::Binary(bytes))).map_err(|error| refusal(error.to_string()))
}

/// 🔢️ Norm snapshot <-> semio value: every number keeps its exact value; an input the snapshot would default, drop or change is refused by name.
pub struct ValueHub;
impl<S: NormSnapshot> Serializer<S> for ValueHub {
    const INTO: Dialect = VALUE;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn serialize(from: &S, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let snapshot: SemioValueSnapshot = value::export(from).map_err(refusal)?;
        packed(&snapshot, control)
    }
}
impl<S: NormSnapshot> Deserializer<S> for ValueHub {
    const FROM: Dialect = VALUE;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<S> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let IoPayload::Binary(bytes) = payload else { return Err(refusal("a semio value payload is a binary pack")) };
        let snapshot = <SemioValueSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| refusal(error.to_string()))?;
        value::import(&snapshot).map(IoOutcome::clean).map_err(refusal)
    }
}

/// 📊️ Norm snapshot -> semio table: one `path`, `value`, `unit` row per input, absent optional inputs as null.
pub struct TableHub;
impl<S: NormSnapshot> Serializer<S> for TableHub {
    const INTO: Dialect = TABLE;
    const FIDELITY: IoFidelity = IoFidelity::Semantic;
    async fn serialize(from: &S, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let table: SemioTableSnapshot = rows::table(&rows::rows(from)).map_err(refusal)?;
        packed(&table, control)
    }
}

/// 📑️ Norm snapshot -> semio document: one heading and one `path`, `value`, `unit` table per top-level input, values as JSON literals.
pub struct DocumentHub;
impl<S: NormSnapshot> Serializer<S> for DocumentHub {
    const INTO: Dialect = DOCUMENT;
    const FIDELITY: IoFidelity = IoFidelity::Semantic;
    async fn serialize(from: &S, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let document: SemioDocumentSnapshot = rows::document(S::ENVELOPE_ID, &rows::rows(from)).map_err(refusal)?;
        packed(&document, control)
    }
}

/// 🛤️ The hub edges of the norm artifact whose dialect is `native`.
pub fn entries<S: NormSnapshot>(native: Dialect) -> Vec<IoEntry> {
    vec![deserializer_entry::<S, ValueHub>(native), serializer_entry::<S, ValueHub>(native), serializer_entry::<S, TableHub>(native), serializer_entry::<S, DocumentHub>(native)]
}

