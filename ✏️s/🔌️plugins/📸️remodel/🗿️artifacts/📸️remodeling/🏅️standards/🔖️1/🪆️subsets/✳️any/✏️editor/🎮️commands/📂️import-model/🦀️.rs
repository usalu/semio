//! 📂️ Remodeling play app commands — `import-model`: asks the host for one model or document file, answered by
//! `importModelFile`.

use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::exchange::exchange_import_accept;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_framework_value_derive::{FromValue, ToValue};

/// 📦️ The file-open request id the host echoes back on `importModelFile`.
pub const REMODELING_MODEL_FILE_OPEN_REQUEST: u64 = 118;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-model")]
pub struct ImportModel {}

/// 📥️ Asks the host for one model or document file.
pub fn handle(_payload: &ImportModel, _doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    Ok(Emit::effect(Effect::RequestFileOpen { max_file_bytes: None, req: semio_plugin::RequestId(REMODELING_MODEL_FILE_OPEN_REQUEST), accept: exchange_import_accept(), read_as: Some("dataUrl".into()), import_action: "importModelFile".into(), multiple: false, args: None }))
}
