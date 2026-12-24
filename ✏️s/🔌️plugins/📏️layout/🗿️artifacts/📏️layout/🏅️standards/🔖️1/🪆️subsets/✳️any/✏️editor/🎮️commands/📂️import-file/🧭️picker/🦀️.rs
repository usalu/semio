//! 🧭️ Layout play app commands command — `pick-import-file`: the shell's file picker, whose file `importFile` then opens.

use crate::config::{LayoutConfig, LayoutConfigMutation};
use crate::import_file;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, RequestId};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "pick-import-file")]
pub struct PickImportFile {}

pub fn handle(_: &PickImportFile, _: &ArtifactView<'_, LayoutSnapshot>, _: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Ok(Emit::effect(Effect::RequestFileOpen { req: RequestId(0x4c494d50), accept: import_file::drop_types().join(","), read_as: Some("dataUrl".into()), import_action: "importFile".into(), args: None, multiple: false, max_file_bytes: Some(import_file::MAX_FILE_BYTES) }))
}
