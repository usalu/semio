//! 🧾️ shooting -> json
//!
//! 🩹️ w5b-close fix (stdio_gap/foreign-lag, not svg/dwg-pattern scope — see w5b-close-report.md):
//! `JsonSnapshot.value` was retyped from `serde_json::Value` to stdio's own lexeme-preserving
//! `JsonValue` by a concurrent stdio wave, breaking this pre-existing leaf's compile (surfaced only
//! after the sibling stale-glue.rs `document`→`artifact` mount was fixed). Mirrors 🗒️note's own
//! identical fix (`✏️s/🔌️plugins/🗒️note/…/🔣️json/…/🦀️.rs`): the structural conversion goes
//! through `dsl::os_pack::json::from_dsl_value` (`DslValue` -> first-party `pack::JsonValue`) then
//! stdio's own `From<pack::JsonValue> for JsonValue` bridge, and stdio's own real
//! `write_json_pretty` — no `serde_json` anywhere in this leaf.
use crate::ShootingSnapshot;
use semio_s_artifact_stdio_json::schema::snapshot::{JsonSnapshot};
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::{write_json_pretty};
use semio_s_artifact_stdio_json::STDIO_JSON_DOCUMENT_SCHEMA;

pub fn serialize(snapshot: &ShootingSnapshot) -> Result<JsonSnapshot, semio_framework_diagnostic::TextError> {
    let _ = STDIO_JSON_DOCUMENT_SCHEMA;
    let value = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(snapshot));
    Ok(JsonSnapshot::from_value(value))
}

pub fn serialize_bytes(snapshot: &ShootingSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(write_json_pretty(&serialize(snapshot)?.value).into_bytes())
}

pub const JSON_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.json", standard: semio_framework_artifact_reference::StandardId("rfc8259"), subset: semio_framework_artifact_reference::SubsetId::ANY };

pub struct ShootingIntoJson;

impl semio_os_kernel::io::io_mechanism::Serializer<ShootingSnapshot> for ShootingIntoJson {
    const INTO: semio_framework_artifact_reference::Dialect = JSON_DIALECT;
    const FIDELITY: semio_framework::io_schema::IoFidelity = semio_framework::io_schema::IoFidelity::Exact;
    async fn serialize(from: &ShootingSnapshot, _: &semio_os_kernel::io::io_mechanism::ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> semio_framework::io_schema::IoResult<semio_framework::io_schema::IoPayload> {
        let wire = serialize(from).map_err(|error| semio_framework::io_schema::IoError::from_value_error(semio_framework_value::ValueError::new(error.kind, error.message)))?;
        Ok(semio_framework::io_schema::IoOutcome::clean(semio_framework::io_schema::IoPayload::Binary(<JsonSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&wire))))
    }
}
