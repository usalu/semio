//! 📋️ Copy, cut and paste of questions and pages through the framework clipboard, each one edit.

use crate::editor::forms::questions::placement::edits::{self, Clipboard, Selection};
use crate::editor::forms::commands::selection::next_id;
use crate::{op::FormMutation, FormQuestion, FormStep};
use semio_framework_value_derive::{FromValue, ToValue};

pub const CLIPBOARD_SCHEMA: &str = "forms.clipboard";

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
struct Fragment {
    #[value(default)]
    steps: Vec<FormStep>,
    #[value(default)]
    questions: Vec<FormQuestion>,
}

/// 📤️ The selection as text, or nothing when it names no live step or question.
pub fn fragment_text(steps: &[FormStep], selected: &[String]) -> Option<String> {
    let selection = edits::resolve_selection(steps, selected);
    if selection.is_empty() { return None; }
    let copy = edits::copying(steps, &selection);
    Some(semio_framework_pack_json::to_json_string(&Fragment { steps: copy.steps, questions: copy.questions }))
}

/// ✂️ The removal a cut performs after copying.
pub fn cut_events(steps: &[FormStep], selected: &[String]) -> Vec<FormMutation> { edits::removal(steps, &edits::resolve_selection(steps, selected)) }

/// 📍️ The selection as a placement a paste request can carry: the page index and the question index, `-1` for the page itself.
pub fn anchor(steps: &[FormStep], selected: &[String]) -> Option<[f64; 3]> {
    let selection = edits::resolve_selection(steps, selected);
    if let Some(id) = &selection.step { return steps.iter().position(|step| step.id == *id).map(|at| [at as f64, -1.0, 0.0]); }
    let last = selection.questions.last()?;
    steps.iter().enumerate().find_map(|(at, step)| step.blocks.iter().position(|question| question.id == *last).map(|index| [at as f64, index as f64, 0.0]))
}

fn anchored(steps: &[FormStep], anchor: Option<[f64; 3]>) -> Selection {
    let Some([step, question, _]) = anchor else { return Selection::default(); };
    let Some(step) = steps.get(step as usize) else { return Selection::default(); };
    if question < 0.0 { return Selection { step: Some(step.id.clone()), questions: Vec::new() }; }
    Selection { step: None, questions: step.blocks.get(question as usize).map(|question| question.id.clone()).into_iter().collect() }
}

/// 📥️ Inserts a copied fragment behind the anchored selection; unreadable text is refused.
pub fn paste_events(steps: &[FormStep], anchor: Option<[f64; 3]>, text: &str) -> Result<Vec<FormMutation>, String> {
    let fragment: Fragment = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    Ok(edits::pasting(steps, &anchored(steps, anchor), &Clipboard { steps: fragment.steps, questions: fragment.questions }, &mut next_id))
}
