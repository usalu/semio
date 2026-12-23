//! 🔣️ Layout play app commands command — `export-json`: downloads the document as its native JSON.

use crate::config::{LayoutConfig, LayoutConfigMutation};
use crate::faults::EXPORT_FAILED;
use semio_framework::kernel::Effect;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_layout_layout_io::interchange::export_document;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-json")]
pub struct ExportJson {}

pub fn handle(_command: &ExportJson, doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    let written = export_document("json", doc.snapshot, &mut |_| true).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(EXPORT_FAILED.code), error))?;
    let data = String::from_utf8(written.value).map_err(|_| EXPORT_FAILED.fault())?;
    let stem = doc.snapshot.name.chars().map(|character| if character.is_alphanumeric() || "-_ ".contains(character) { character } else { '-' }).collect::<String>();
    let filename = format!("{}.json", if stem.trim().is_empty() { "layout" } else { stem.trim() });
    Ok(Emit::effect(Effect::DownloadMediaExport { filename, mime_type: "application/json".into(), data, encoding: None }))
}
