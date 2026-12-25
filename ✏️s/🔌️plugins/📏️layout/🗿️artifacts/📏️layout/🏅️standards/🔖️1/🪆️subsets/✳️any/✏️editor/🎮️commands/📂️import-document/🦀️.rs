//! 📂️ Layout play app commands command — `import-document`: opens a file as the document, its drawings as owned Drawing members.

use crate::config::{LayoutConfig, LayoutConfigMutation};
use crate::faults::{IMPORT_FAILED, MEDIA_UNSUPPORTED};
use crate::import_file::MAX_PAYLOAD_BYTES;
use pack::snapshot::ArtifactPack;
use semio_framework::kernel::Effect;
use semio_framework_diagnostic::notice::Notice;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::app::{ChildEmitGenesis, ChildEmitPreparation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, ViewModel};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_layout_layout_io::interchange::import_for_publication;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations_content::replace_document::ReplaceDocument;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_ui_locale::Locale;

/// 🗂️ The file extensions a document opens from, beside the format each is read as.
pub const DOCUMENT_FORMATS: &[(&str, &str)] = &[("svg", "svg"), ("dxf", "dxf"), ("dwg", "dwg"), ("pdf", "pdf"), ("json", "json"), ("idml", "idml"), ("step", "step"), ("stp", "step"), ("zip", "zip")];

/// 🔎️ The format the extension of `name` states.
pub fn format_of(name: &str) -> Option<&'static str> {
    let extension = name.rsplit_once('.')?.1.to_ascii_lowercase();
    DOCUMENT_FORMATS.iter().find(|(candidate, _)| *candidate == extension).map(|(_, format)| *format)
}

/// 📨️ A file the shell hands over to open: its data URL and name.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-document")]
pub struct ImportDocument {
    pub payload: String,
    pub name: String,
}

/// 🧾️ The bytes of an admitted data URL.
pub fn payload_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    let body = payload.strip_prefix("data:").and_then(|rest| rest.split_once(";base64,")).ok_or_else(|| MEDIA_UNSUPPORTED.fault())?.1;
    if payload.len() > MAX_PAYLOAD_BYTES {
        return Err(MEDIA_UNSUPPORTED.fault());
    }
    semio_framework::kernel::media_export_bytes(body, Some("base64")).map_err(|_| MEDIA_UNSUPPORTED.fault())
}

/// 📥️ The one edit that makes `name` the document, with what the import had to adjust. `proceed` answers `false` to cancel.
pub fn publication(name: &str, bytes: &[u8], doc: &ArtifactView<'_, LayoutSnapshot>, proceed: &mut dyn FnMut(usize, usize) -> bool) -> Result<(Emit<LayoutMutation, LayoutConfigMutation>, Vec<Notice>), Fault> {
    let format = format_of(name).ok_or_else(|| MEDIA_UNSUPPORTED.fault())?;
    let operation = doc.operation()?;
    let title = name.rsplit_once('.').map_or(name, |(title, _)| title);
    let imported = import_for_publication(format, bytes, title, &mut |index| operation.entity_id("drawing", &format!("import-document-{index}")).map_err(|error| format!("{error:?}")), &mut |progress| proceed(progress.completed, progress.total))
        .map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(IMPORT_FAILED.code), error))?;
    let mut emit = Emit::mutations(vec![LayoutMutation::ReplaceDocument(ReplaceDocument { document: imported.document.clone() })]);
    for member in &imported.drawings {
        let slot = if imported.document.background_drawing.as_ref().is_some_and(|document| document.handle.child_id == member.child_id) { "backgroundDrawing" } else { "pages" };
        let target = imported.document.background_drawing.iter().chain(imported.document.pages.iter().filter_map(|page| page.background_drawing.as_ref())).find(|candidate| candidate.handle.child_id == member.child_id).map(|candidate| candidate.handle.target.clone()).ok_or_else(|| IMPORT_FAILED.fault())?;
        let genesis = ChildEmitGenesis { reference: target, initial_pack: member.drawing.encode_pack() };
        emit.child_preparations.push_back(ChildEmitPreparation::with_genesis::<DrawingSnapshot, DrawingMutation>(slot, member.child_id.clone(), genesis, Vec::new()));
    }
    Ok((emit, imported.notices))
}

/// 📣️ The message naming the file and every adjustment in the language of the invoking window.
pub fn notice_effect(name: &str, notices: &[Notice], view: Option<&ViewModel>) -> Option<Effect> {
    let view = view.filter(|_| !notices.is_empty())?;
    let list = notices.iter().map(|notice| if view.locale == Locale::De { notice.text.de.as_str() } else { notice.text.en.as_str() }).collect::<Vec<_>>().join("; ");
    Some(Effect::Notify { message: format!("{name}: {list}") })
}

pub fn handle(command: &ImportDocument, doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Ok(publication(&command.name, &payload_bytes(&command.payload)?, doc, &mut |_, _| true)?.0)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
