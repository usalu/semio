//! 🚪️ drawing -> json — foreign `Serializer<DrawingSnapshot>` (design.md §3). Real: bridges via
//! stdio's own real RFC8259 text writer (`write_json_pretty`), not `serde_json::to_string`, since
//! `JsonSnapshot.value` is stdio's own lexeme-preserving `JsonValue` model. `IoFidelity::Exact`.
//! Goes through `semio_framework_value::ToValue`/`semio_framework_pack_json::from_dsl_value` — no `serde_json` anywhere in this file.

use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::{write_json_pretty, write_json_text};
use semio_s_artifact_stdio_json::JsonSnapshot;

pub const JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId::ANY };

/// 🔣️ The RFC 8259 text of one drawing document, shared by the borrowed serializer and the owned export job: pretty, and compact
/// once it carries pictures, whose samples would take five times as many bytes on lines of their own.
pub fn drawing_snapshot_json_text(from: &DrawingSnapshot) -> String {
    let value = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(from));
    let write = if from.assets.is_empty() { write_json_pretty } else { write_json_text };
    write(&JsonSnapshot::from_value(value).value)
}

pub struct DrawingIntoJson;

impl Serializer<DrawingSnapshot> for DrawingIntoJson {
    const INTO: Dialect = JSON_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    const OWNED_FACTORY: Option<semio_os_kernel::io::io_mechanism::OwnedSerializerFactory> = Some(crate::owned::JSON_FACTORY);
    async fn serialize(from: &DrawingSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        Ok(IoOutcome::clean(IoPayload::Text(drawing_snapshot_json_text(from))))
    }
}
