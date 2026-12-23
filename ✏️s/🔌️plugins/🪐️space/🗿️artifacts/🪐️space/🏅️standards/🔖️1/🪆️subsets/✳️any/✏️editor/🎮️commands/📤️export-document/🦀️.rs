//! 📤️ SpaceIndexEditor command `export-document`: answers a download of the artifact index as the table shows it.
//! @see ../../../🚪️io/🔀️exchange/🦀️.rs

use crate::editor::space_index::config::{SpaceIndexConfig, SpaceIndexConfigMutation};
use crate::standards::v1::subsets::any::io::exchange::export_file;
use crate::standards::v1::subsets::any::schema::mutations::SSpaceMutation;
use crate::standards::v1::subsets::any::schema::snapshot::SSpaceSnapshot;
use semio_plugin::kernel::Effect;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, ViewModel};
use semio_s_artifact_space_space_schema::standards::v1::subsets::any::schema::artifact_items::SPACE_EXPORT_STDIO_KINDS;
use semio_ui_locale::LocalizedLabel;

#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-document")]
pub struct ExportDocument {
    pub format: String,
}

/// 🎛️ The export choices, one per export kind.
pub fn export_options() -> Vec<semio_plugin::ActionArgOption> {
    SPACE_EXPORT_STDIO_KINDS
        .iter()
        .map(|kind| {
            let format = kind.trim_start_matches("stdio.");
            let label = match format {
                "json" => LocalizedLabel::native("JSON: the artifact index, without documents", "JSON: der Artefaktindex, ohne Dokumente"),
                "txt" => LocalizedLabel::native("Text: the artifact index, without documents", "Text: der Artefaktindex, ohne Dokumente"),
                "zip" => LocalizedLabel::native("ZIP: index text and JSON, without documents", "ZIP: Indextext und JSON, ohne Dokumente"),
                other => LocalizedLabel::native(other, other),
            };
            semio_plugin::ActionArgOption::new(format, label)
        })
        .collect()
}

/// 📣️ What the file does not carry, in the language of the view that asked.
pub fn notice(view: &ViewModel) -> Effect {
    let message = LocalizedLabel::native("The file lists the artifacts of this space; their contents are not included. Export each artifact on its own.", "Die Datei listet die Artefakte dieses Space; deren Inhalte sind nicht enthalten. Exportieren Sie jedes Artefakt einzeln.");
    Effect::Notify { message: message.resolve(view.terminology, view.locale).to_string() }
}

pub fn handle(payload: &ExportDocument, doc: &ArtifactView<'_, SSpaceSnapshot>, cfg: &ConfigView<'_, SpaceIndexConfig>) -> Result<Emit<SSpaceMutation, SpaceIndexConfigMutation>, Fault> {
    let indexed = &cfg.snapshot.indexed_artifacts;
    let artifacts = if indexed.is_empty() { doc.snapshot.artifacts.clone() } else { indexed.clone() };
    let shown = SSpaceSnapshot { schema: doc.snapshot.schema.clone(), space_id: doc.snapshot.space_id.clone(), artifacts };
    let file = export_file(&shown, payload.format.trim()).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("s.space.index.export.format"), error.to_string()))?;
    let (data, encoding) = match String::from_utf8(file.bytes) {
        Ok(text) => (text, None),
        Err(error) => (semio_framework_io_base64::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    Ok(Emit::effect(Effect::DownloadMediaExport { filename: file.name, mime_type: file.mime.to_string(), data, encoding }))
}
