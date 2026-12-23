//! 🐚️ 🐚️ Remodeling play app commands command — `export-qc-report`.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, FaultCode, FaultOrigin, ViewModel};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::remodeling_labels;
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-qc-report")]
pub struct ExportQcReport {}

pub fn handle(_payload: &ExportQcReport, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let Some(qc) = doc.snapshot.results.qc.as_ref() else { return Ok(Emit::default()) };
    let data = serde_json::to_string_pretty(qc).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("remodeling.qc-report.encode"), format!("The quality report could not be written: {error}")))?;
    Ok(Emit::effect(Effect::DownloadMediaExport { filename: "remodeling-qc-report.json".into(), mime_type: "application/json".into(), data, encoding: None }))
}

/// 📣️ Says what the export did: a report file was written, or there is no report yet; silent without a presentation context.
pub fn notice(doc: &ArtifactView<'_, RemodelingSnapshot>, view: Option<&ViewModel>) -> Vec<Effect> {
    let notice = view.map(|view| {
        let labels = remodeling_labels(view);
        let label = if doc.snapshot.results.qc.is_some() { labels.qc_report_saved } else { labels.qc_report_missing };
        Effect::Notify { message: label.as_str().into() }
    });
    notice.into_iter().collect()
}

/// 🩹️ The export's fault in the language of the view that asked; unchanged without a presentation context.
pub fn localized_fault(fault: Fault, view: Option<&ViewModel>) -> Fault {
    match view {
        Some(view) => Fault::new(FaultOrigin::App, FaultCode::new("remodeling.qc-report.encode"), remodeling_labels(view).qc_report_unwritable.as_str().to_string()),
        None => fault,
    }
}
