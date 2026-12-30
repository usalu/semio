//! 💡 Shared revision-bound document evidence draft assembly.

use semio_plugin::app::{TextDraftView, TextWindowKit};
use semio_plugin::{BuiltNode, UiAssemblyResult, UiPublicationRevision};
use crate::{action_args_map, handcrafted_panels::stack, render_text, ui_value_text};
use semio_ui_locale::Locale;

/// 🗣️ Localized labels and validation copy for one evidence record.
pub struct DraftCopy {
    pub name: &'static str,
    pub save: &'static str,
    pub syntax: &'static str,
    pub validation: &'static str,
    pub instructions: &'static str,
}

/// 💾️ Assembles a revision-bound draft that saves an evidence record through setField.
pub fn render(
    surface_id: String,
    path: &str,
    text: String,
    locale: Locale,
    revision: UiPublicationRevision,
    copies: [DraftCopy; 2],
) -> UiAssemblyResult<BuiltNode> {
    let labels = &copies[usize::from(locale == Locale::De)];
    let (discard, conflict, applying, cancel, failed, path_label, line, column) = match locale {
        Locale::En => ("Discard", "The document changed. Copy or discard the draft before saving.", "Saving…", "Cancel", "Saving failed. The draft is retained.", "Path", "Line", "Column"),
        Locale::De => ("Verwerfen", "Das Dokument wurde geändert. Entwurf vor dem Speichern kopieren oder verwerfen.", "Speichern läuft …", "Abbrechen", "Speichern fehlgeschlagen. Der Entwurf bleibt erhalten.", "Pfad", "Zeile", "Spalte"),
    };
    let arguments = action_args_map(vec![("path", ui_value_text(path)?)])?;
    let editor = TextWindowKit::render_draft_named(&TextDraftView {
        surface_id,
        text,
        language: None,
        action_id: "setField".into(),
        argument: "valueJson".into(),
        arguments: Some(arguments),
        publication_revision: revision,
        apply_label: labels.save.into(),
        discard_label: discard.into(),
        conflict_label: conflict.into(),
        applying_label: applying.into(),
        cancel_label: cancel.into(),
        failed_label: failed.into(),
        syntax_error_label: labels.syntax.into(),
        validation_error_label: labels.validation.into(),
        path_label: path_label.into(),
        line_label: line.into(),
        column_label: column.into(),
    }, locale, copies[0].name, copies[1].name)?;
    stack(vec![render_text(labels.instructions)?, editor])
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
