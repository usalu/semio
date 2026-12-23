//! 🧺️ What a selection gesture acts on: the ids its event carries, else the framework selection.

use crate::editor::forms::questions::placement::edits::{resolve_selection, Selection};
use crate::editor::forms::support::forms_fault;
use crate::schema::create_form_id;
use crate::FormStep;
use semio_plugin::Fault;

/// 🎯️ Named blocks win over the framework selection; nothing to act on is refused.
pub fn targets(steps: &[FormStep], block_ids: &[String], selected: &[String]) -> Result<Selection, Fault> {
    let selection = resolve_selection(steps, if block_ids.is_empty() { selected } else { block_ids });
    if !block_ids.is_empty() && selection.questions.len() != block_ids.len() { return Err(forms_fault("forms.question.missing")); }
    if selection.is_empty() { return Err(forms_fault("forms.selection.empty")); }
    Ok(selection)
}

/// 🪪️ A new identity for a copied step or question.
pub fn next_id(prefix: &str) -> String { create_form_id(prefix) }
