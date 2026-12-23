//! 🧩️ `s.stdio.json@rfc8259/*` → `s.bim.model@1/*`: the model document read back from the JSON the serializer writes; a duplicate or ill-typed member is refused.

use crate::standards::v1::subsets::any::io::export::json_model::JSON_DIALECT;
use semio_framework::io_schema::{Confidence, IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::Dialect;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_os_kernel::io::io_mechanism::Deserializer;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::BIM_MODEL_DOCUMENT_SCHEMA;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;

fn text_of(payload: &IoPayload) -> Result<&str, String> {
    match payload {
        IoPayload::Text(text) => Ok(text),
        IoPayload::Binary(bytes) => std::str::from_utf8(bytes).map_err(|error| error.to_string()),
    }
}

/// 📥️ The model of a JSON document.
pub fn import_json(text: &str) -> Result<ModelSnapshot, String> {
    let model: ModelSnapshot = from_json_str(text.trim_start_matches('\u{feff}'), JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    if model.schema != BIM_MODEL_DOCUMENT_SCHEMA {
        return Err(format!("the document schema is '{}', not '{BIM_MODEL_DOCUMENT_SCHEMA}'", model.schema));
    }
    Ok(model)
}

/// 🧾️ The JSON deserializer of the BIM model.
pub struct JsonIntoModel;

impl Deserializer<ModelSnapshot> for JsonIntoModel {
    const FROM: Dialect = JSON_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Exact;

    async fn sniff(payload: &IoPayload) -> Confidence {
        match text_of(payload) {
            Ok(text) if text.trim_start().starts_with('{') && text.contains(BIM_MODEL_DOCUMENT_SCHEMA) => Confidence::High,
            _ => Confidence::None,
        }
    }

    async fn deserialize(payload: &IoPayload, _: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<ModelSnapshot> {
        let model = text_of(payload).and_then(import_json).map_err(|message| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("JsonIntoModel: {message}"))))?;
        Ok(IoOutcome::clean(model))
    }
}
