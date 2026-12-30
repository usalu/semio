//! ✂️ The source window that applies a draft's change ranges instead of the whole text, so a small edit of a large document
//! fits one command, and that says so when a document is too large to edit as text.

use super::*;
use semio_plugin::{apply_draft_changes, DraftChange};

/// 📏️ The largest source a source window opens as an editable draft.
pub const SNAPSHOT_SOURCE_TEXT_MAXIMUM_BYTES: usize = 1_024 * 1_024;

fn too_large(locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let limit = SNAPSHOT_SOURCE_TEXT_MAXIMUM_BYTES / (1_024 * 1_024);
    let message = match locale {
        Locale::En => format!("This document is too large to edit as text (more than {limit} MiB of source). Edit it with the Inspector or Details, or save it as .gltf and use a text editor."),
        Locale::De => format!("Dieses Dokument ist zu groß, um es als Text zu bearbeiten (mehr als {limit} MiB Quelltext). Bearbeiten Sie es mit Inspektor oder Details oder speichern Sie es als .gltf und verwenden Sie einen Texteditor."),
    };
    ui::column().grow(true).try_id(SOURCE_DRAFT_ID).map_err(|_| error("ui.snapshot-source.notice-id"))?.try_child(ui::text(label(&message)?).try_build().map_err(|_| error("ui.snapshot-source.notice"))?).map_err(|_| error("ui.snapshot-source.notice"))?.try_build().map_err(|_| error("ui.snapshot-source.notice"))
}

/// 📜️ The source draft of one document publication whose Apply sends `action_id` the changed ranges; `None` stands for a source
/// the caller already knows to be too large to produce.
pub fn render_snapshot_source_changes(source: Option<String>, action_id: &str, publication_revision: ui_contract::UiPublicationRevision, locale: Locale, requests: Option<&semio_plugin::WindowResourceRequests<'_>>) -> UiAssemblyResult<BuiltNode> {
    match source {
        Some(source) if source.len() <= SNAPSHOT_SOURCE_TEXT_MAXIMUM_BYTES => action_text_draft_with_resources(SOURCE_DRAFT_ID, source, Some("json".into()), action_id, TextWindowKit::SPLICES_ARGUMENT, None, labels(locale), Some(publication_revision), requests),
        _ => too_large(locale),
    }
}

/// 🩹️ `source` with the draft's change list (`[{"offset", "delete", "insert"}]`, in Unicode scalar values of `source`) applied;
/// `None` when the list is malformed or does not fit the text.
pub fn snapshot_source_with_changes(source: &str, changes: &str) -> Option<String> {
    let parsed = semio_framework_pack_json::parse(changes, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    let parsed = semio_framework_pack_json::to_dsl_value(&parsed);
    let changes = parsed.as_array()?.iter().map(|change| {
        let number = |key: &str| change.get(key).and_then(DslValue::as_u64).and_then(|value| usize::try_from(value).ok());
        Some(DraftChange { offset: number("offset")?, delete: number("delete")?, insert: change.get("insert")?.as_str()?.to_owned() })
    }).collect::<Option<Vec<_>>>()?;
    apply_draft_changes(source, &changes)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
