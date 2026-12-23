//! 🔀️ `s.bim.model@1/*` <-> the `s.stdio.semio@v1` hubs `model`, `mesh`, `brep` and `table`.
//!
//! Convention of every edge: metres, `z` up, right-handed, world coordinates (site elevation, building origin, rotation and elevation, storey elevation applied). Every edge is `Lossy` and returns
//! one warning per kind of information it drops.

use semio_framework::io_schema::{IoError, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::{Diagnostic, FaultCode, Severity};
use semio_framework_pack::snapshot::ArtifactPack;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry, IoRunControl};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;

#[path = "📤️export/🦀️.rs"]
pub mod export;
#[path = "📥️import/🦀️.rs"]
pub mod import;

/// 🪪️ The semio `model` hub.
pub const MODEL: Dialect = hub("model");
/// 🪪️ The semio `mesh` hub.
pub const MESH: Dialect = hub("mesh");
/// 🪪️ The semio `brep` hub.
pub const BREP: Dialect = hub("brep");
/// 🪪️ The semio `table` hub.
pub const TABLE: Dialect = hub("table");

const fn hub(subset: &'static str) -> Dialect {
    Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId(subset) }
}

/// 🏷️ The property set of a semio `model` element that carries what the BIM element has and a semio element has no field for.
pub const SOURCE_SET: &str = "Semio_Bim";

/// ⚠️ One typed loss warning.
fn loss(code: &'static str, message: impl Into<String>) -> Diagnostic {
    Diagnostic { code: FaultCode::new(code), severity: Severity::Warning, span: Default::default(), message: message.into(), expected: None, scope: Default::default() }
}

fn refused(message: impl Into<String>) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message.into()))
}

fn checkpoint(control: &mut IoRunControl<'_, '_>) -> Result<(), IoError> {
    control.checkpoint().map_err(IoError::from_value_error)
}

fn packed<S: ArtifactPack>(snapshot: &S, diagnostics: Vec<Diagnostic>) -> IoResult<IoPayload> {
    Ok(semio_framework::io_schema::IoOutcome { value: IoPayload::Binary(snapshot.encode_pack()), diagnostics })
}

fn unpacked<S: ArtifactPack>(payload: &IoPayload, leaf: &str) -> Result<S, IoError> {
    let IoPayload::Binary(bytes) = payload else { return Err(refused(format!("{leaf}: expected the binary pack of the hub snapshot"))) };
    S::decode_pack(bytes).map_err(|error| refused(format!("{leaf}: {error}")))
}

/// 🧾️ The hub rows of the BIM model whose native dialect is `native`: four exports and three imports.
pub fn entries(native: Dialect) -> [IoEntry; 7] {
    [
        serializer_entry::<ModelSnapshot, export::ModelIntoSemioModel>(native),
        serializer_entry::<ModelSnapshot, export::ModelIntoSemioMesh>(native),
        serializer_entry::<ModelSnapshot, export::ModelIntoSemioBrep>(native),
        serializer_entry::<ModelSnapshot, export::ModelIntoSemioTable>(native),
        deserializer_entry::<ModelSnapshot, import::SemioModelIntoModel>(native),
        deserializer_entry::<ModelSnapshot, import::SemioMeshIntoModel>(native),
        deserializer_entry::<ModelSnapshot, import::SemioBrepIntoModel>(native),
    ]
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
