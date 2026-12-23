//! 🧵️ `s.bim.model@1/*` → `s.stdio.json@rfc8259/*`: the whole model document as indented JSON written by the stdio JSON codec.
//! 🔖 `IoFidelity::Exact`: the deserializer reads the same document back.

use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::{parse_json_text, write_json_pretty};

/// 🪪️ The RFC 8259 dialect of the model document.
pub const JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId::ANY };

/// ✍️ The JSON text of the whole model.
pub fn export_json(model: &ModelSnapshot) -> Result<String, String> {
    let value = parse_json_text(&semio_framework_pack_json::to_json_string(model)).map_err(|error| format!("{error:?}"))?;
    Ok(write_json_pretty(&value))
}

/// 🧾️ The JSON serializer of the BIM model.
pub struct ModelIntoJson;

impl Serializer<ModelSnapshot> for ModelIntoJson {
    const INTO: Dialect = JSON_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;
    async fn serialize(from: &ModelSnapshot, _: &ArchiveChildren, _: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let text = export_json(from).map_err(|message| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("ModelIntoJson: {message}"))))?;
        Ok(IoOutcome::clean(IoPayload::Text(text)))
    }
}
