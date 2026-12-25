//! 🚪️ Every foreign hop of `s.energy.model`: files (JSON, TXT, ZIP, IDF, epJSON) and the semio `model`, `mesh`, `brep` and `table` hubs.

use crate::export::report::warnings;
use crate::export::semio::{brep::brep_of, building::model_of, mesh::mesh_of, table::table_of};
use crate::import::semio::{building::energy_of as energy_of_model, mesh::energy_of as energy_of_mesh};
use crate::snapshot::EnergyModelSnapshot as Snapshot;
use pack::snapshot::{ArtifactDsl, ArtifactPack};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::notice::Noticed;
use semio_framework_diagnostic::Diagnostic;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, ArchiveChildren, Deserializer, IoEntry, IoRunControl, Serializer};
use semio_os_kernel::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_s_artifact_stdio_semio_brep_snapshot::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_mesh_snapshot::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_model_snapshot::schema::snapshot::SemioModelSnapshot;
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableSnapshot;
use std::sync::OnceLock;

/// 🪪️ This artifact's own dialect.
pub const NATIVE: Dialect = dialect("s.energy.model", "1", "*");
pub const MODEL: Dialect = dialect("s.stdio.semio", "v1", "model");
pub const MESH: Dialect = dialect("s.stdio.semio", "v1", "mesh");
pub const BREP: Dialect = dialect("s.stdio.semio", "v1", "brep");
pub const TABLE: Dialect = dialect("s.stdio.semio", "v1", "table");
pub const JSON: Dialect = dialect("s.stdio.json", "rfc8259", "*");
pub const TXT: Dialect = dialect("s.stdio.txt", "utf-8", "*");
pub const ZIP: Dialect = dialect("s.stdio.zip", "2.0", "*");
pub const IDF: Dialect = dialect("s.stdio.idf", "25.2", "*");
pub const EPJSON: Dialect = dialect("s.stdio.epjson", "25.2", "*");

const fn dialect(artifact_kind: &'static str, standard: &'static str, subset: &'static str) -> Dialect {
    Dialect { artifact_kind, standard: StandardId(standard), subset: SubsetId(subset) }
}

fn invalid(message: impl std::fmt::Display) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message.to_string()))
}

fn bytes(payload: &IoPayload) -> &[u8] {
    match payload {
        IoPayload::Binary(bytes) => bytes,
        IoPayload::Text(text) => text.as_bytes(),
    }
}

fn text(bytes: Vec<u8>) -> IoResult<IoPayload> {
    String::from_utf8(bytes).map(|text| IoOutcome::clean(IoPayload::Text(text))).map_err(invalid)
}

fn pack<H: ArtifactPack>(result: Result<(H, Vec<Diagnostic>), ValueError>) -> IoResult<IoPayload> {
    let (hub, diagnostics) = result.map_err(IoError::from_value_error)?;
    Ok(IoOutcome { value: IoPayload::Binary(hub.encode_pack()), diagnostics })
}

fn unpack<H: ArtifactPack>(payload: &IoPayload) -> Result<H, IoError> {
    H::decode_pack(bytes(payload)).map_err(invalid)
}

fn imported(result: Result<(Snapshot, Vec<Diagnostic>), ValueError>) -> IoResult<Snapshot> {
    let (value, diagnostics) = result.map_err(IoError::from_value_error)?;
    Ok(IoOutcome { value, diagnostics })
}

fn checkpoint(control: &mut IoRunControl<'_, '_>) -> Result<(), IoError> {
    control.checkpoint().map_err(IoError::from_value_error)
}

macro_rules! export_route {
    ($name:ident, $into:expr, $fidelity:ident, |$from:ident| $body:expr) => {
        pub struct $name;
        impl Serializer<Snapshot> for $name {
            const INTO: Dialect = $into;
            const FIDELITY: IoFidelity = IoFidelity::$fidelity;
            async fn serialize($from: &Snapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
                checkpoint(control)?;
                $body
            }
        }
    };
}

macro_rules! import_route {
    ($name:ident, $from:expr, $fidelity:ident, |$payload:ident| $body:expr) => {
        pub struct $name;
        impl Deserializer<Snapshot> for $name {
            const FROM: Dialect = $from;
            const FIDELITY: IoFidelity = IoFidelity::$fidelity;
            async fn deserialize($payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<Snapshot> {
                checkpoint(control)?;
                $body
            }
        }
    };
}

export_route!(IntoModel, MODEL, Lossy, |from| pack::<SemioModelSnapshot>(model_of(from)));
import_route!(FromModel, MODEL, Lossy, |payload| imported(energy_of_model(&unpack::<SemioModelSnapshot>(payload)?)));
export_route!(IntoMesh, MESH, Lossy, |from| pack::<SemioMeshSnapshot>(mesh_of(from)));
import_route!(FromMesh, MESH, Lossy, |payload| imported(energy_of_mesh(&unpack::<SemioMeshSnapshot>(payload)?)));
export_route!(IntoBrep, BREP, Lossy, |from| pack::<SemioBrepSnapshot>(brep_of(from)));
export_route!(IntoTable, TABLE, Lossy, |from| pack::<SemioTableSnapshot>(table_of(from)));

export_route!(IntoJson, JSON, Exact, |from| text(crate::export::json::serialize_bytes(from).map_err(invalid)?));
import_route!(FromJson, JSON, Exact, |payload| {
    crate::import::any::deserialize_json(bytes(payload)).map(noticed).map_err(invalid)
});
export_route!(IntoTxt, TXT, Exact, |from| Ok(IoOutcome::clean(IoPayload::Text(from.print_dsl()))));
import_route!(FromTxt, TXT, Exact, |payload| crate::import::txt::deserialize_bytes(bytes(payload)).map(noticed).map_err(invalid));
export_route!(IntoZip, ZIP, Exact, |from| crate::export::zip::serialize_bytes(from).map(|bytes| IoOutcome::clean(IoPayload::Binary(bytes))).map_err(invalid));
import_route!(FromZip, ZIP, Exact, |payload| crate::import::zip::deserialize_bytes(bytes(payload)).map(IoOutcome::clean).map_err(invalid));

fn noticed(read: Noticed<Snapshot>) -> IoOutcome<Snapshot> {
    IoOutcome { diagnostics: warnings(&read.notices), value: read.value }
}

export_route!(IntoIdf, IDF, Lossy, |from| {
    let written = crate::export::idf::serialize_noticed(from).map_err(invalid)?;
    Ok(IoOutcome { value: IoPayload::Text(written.value), diagnostics: warnings(&written.notices) })
});
import_route!(FromIdf, IDF, Semantic, |payload| crate::import::idf::deserialize_bytes(bytes(payload)).map(noticed).map_err(invalid));
export_route!(IntoEpjson, EPJSON, Lossy, |from| {
    let written = crate::export::epjson::serialize_bytes_noticed(from).map_err(invalid)?;
    Ok(IoOutcome { value: text(written.value)?.value, diagnostics: warnings(&written.notices) })
});
import_route!(FromEpjson, EPJSON, Lossy, |payload| crate::import::epjson::deserialize_bytes(bytes(payload)).map(noticed).map_err(invalid));

/// 🗂️ Every registered hop, exports first, then imports.
pub fn entries() -> &'static [IoEntry] {
    static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
    ENTRIES
        .get_or_init(|| {
            vec![
                serializer_entry::<Snapshot, IntoJson>(NATIVE),
                serializer_entry::<Snapshot, IntoTxt>(NATIVE),
                serializer_entry::<Snapshot, IntoZip>(NATIVE),
                serializer_entry::<Snapshot, IntoIdf>(NATIVE),
                serializer_entry::<Snapshot, IntoEpjson>(NATIVE),
                serializer_entry::<Snapshot, IntoModel>(NATIVE),
                serializer_entry::<Snapshot, IntoMesh>(NATIVE),
                serializer_entry::<Snapshot, IntoBrep>(NATIVE),
                serializer_entry::<Snapshot, IntoTable>(NATIVE),
                deserializer_entry::<Snapshot, FromJson>(NATIVE),
                deserializer_entry::<Snapshot, FromTxt>(NATIVE),
                deserializer_entry::<Snapshot, FromZip>(NATIVE),
                deserializer_entry::<Snapshot, FromIdf>(NATIVE),
                deserializer_entry::<Snapshot, FromEpjson>(NATIVE),
                deserializer_entry::<Snapshot, FromModel>(NATIVE),
                deserializer_entry::<Snapshot, FromMesh>(NATIVE),
            ]
        })
        .as_slice()
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
