//! 🧩️ Forms contributions: the host-declared plugin contributions parsed from the configuration, the question kind routes and the extension question rendering and catalogue kinds shared by the builder, the try wizard and the inspection panel.

use crate::forms_config::FormsConfig;
use crate::question_extensions::{question_kind_registry, ExtensionSurface, QuestionKindProblemCode};
use crate::editor::forms::support::{ui_admit, ui_label, FORMS_PLAY_APP_ID};
use crate::editor::forms::terminology::{forms_play_labels, FormsLabels};
use crate::{FormQuestion, FORM_BUILTIN_KINDS};
use semio_framework::ProgramContributionEntry;
use semio_framework_pack_json::Object;
use semio_plugin::IconName;
use semio_ui_contract::{self as ui, Buildable, HasBase, HasChildren};

//#region 🔖️Contributions
pub fn parse_contributions(config: &FormsConfig) -> Vec<ProgramContributionEntry> {
    semio_framework::parse_contributions(&config.contributions_json)
}

pub use crate::question_extensions::FORMS_QUESTION_KIND_TOPIC;

/// 🧩️ Supplies editor authority and localized diagnostics to the shared question slots; the authoring surface also names refused contributions of the same kind.
pub fn render_extension_question(question: &FormQuestion, values: &Object, contributions: &[ProgramContributionEntry], surface: ExtensionSurface<'_>, interactive: bool, labels: &FormsLabels) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let slots = crate::question_extensions::render_extension_question(question, values, contributions, FORMS_PLAY_APP_ID, surface, interactive, labels.extension_unavailable.as_str())?;
    if !matches!(surface, ExtensionSurface::Blueprint) {
        return Ok(slots);
    }
    let lines = question_kind_problem_lines(contributions, labels, Some(&question.kind));
    if lines.is_empty() {
        return Ok(slots);
    }
    let mut column = ui_admit(ui::column().try_id(format!("{}.extension.diagnostics", question.id)))?;
    for (position, line) in lines.iter().enumerate() {
        column = ui_admit(column.try_child(ui_admit(ui_admit(ui::text(ui_label(line)?).try_id(format!("{}.extension.problem.{position}", question.id)))?.try_build())?))?;
    }
    ui_admit(ui_admit(column.try_child(slots))?.try_build())
}

pub const QUESTION_KIND_PROBLEM_LIMIT: usize = 16;

/// 🚨️ One localized line per refused contribution, optionally only those of one question kind.
pub fn question_kind_problem_lines(contributions: &[ProgramContributionEntry], labels: &FormsLabels, kind: Option<&str>) -> Vec<String> {
    question_kind_registry(contributions)
        .problems
        .into_iter()
        .filter(|problem| kind.is_none_or(|kind| problem.question_kind.as_deref() == Some(kind)))
        .take(QUESTION_KIND_PROBLEM_LIMIT)
        .map(|problem| {
            let message = match problem.code {
                QuestionKindProblemCode::Invalid => labels.extension_invalid.as_str().to_owned(),
                QuestionKindProblemCode::Reserved => labels.extension_reserved.as_str().to_owned(),
                QuestionKindProblemCode::Duplicate => format!("{} {}", labels.extension_duplicate.as_str(), problem.winner.as_deref().unwrap_or_default()),
            };
            match &problem.question_kind {
                Some(kind) => format!("{}: {message} ({kind})", problem.plugin_id),
                None => format!("{}: {message}", problem.plugin_id),
            }
        })
        .collect()
}

/// 🗂️ Every kind offered by the catalogue/inspector kind selector: the built-in kinds (labeled from
/// `labels`) followed by every contributed extension kind. Shared by the blueprint builder's palette, the
/// catalogue panel, and the inspection panel's kind select.
pub fn catalogue_kinds(contributions: &[ProgramContributionEntry], view: &semio_plugin::ViewModel) -> Vec<(String, String, IconName)> {
    let labels = forms_play_labels(view);
    let mut kinds: Vec<(String, String, IconName)> = FORM_BUILTIN_KINDS
        .iter()
        .map(|kind| {
            let (label, icon): (&str, &str) = match *kind {
                "text" => (labels.kind_text.as_str(), "type"),
                "longText" => (labels.kind_long_text.as_str(), "align-left"),
                "number" => (labels.kind_number.as_str(), "hash"),
                "slider" => (labels.kind_slider.as_str(), "sliders-horizontal"),
                "boolean" => (labels.kind_boolean.as_str(), "toggle-left"),
                "single" => (labels.kind_single.as_str(), "circle-dot"),
                "multi" => (labels.kind_multi.as_str(), "list-checks"),
                "date" => (labels.kind_date.as_str(), "calendar"),
                "color" => (labels.kind_color.as_str(), "palette"),
                "image" => (labels.kind_image.as_str(), "image"),
                "file" => (labels.kind_file.as_str(), "file"),
                "vector" => (labels.kind_vector.as_str(), "move-3d"),
                "note" => (labels.kind_note.as_str(), "sticky-note"),
                "email" => (labels.kind_email.as_str(), "edit-3"),
                "url" => (labels.kind_url.as_str(), "link"),
                "phone" => (labels.kind_phone.as_str(), "smartphone"),
                "time" => (labels.kind_time.as_str(), "clock"),
                "dateTime" => (labels.kind_date_time.as_str(), "calendar-days"),
                "rating" => (labels.kind_rating.as_str(), "sparkles"),
                "scale" => (labels.kind_scale.as_str(), "ruler"),
                "ranking" => (labels.kind_ranking.as_str(), "list-ordered"),
                "matrix" => (labels.kind_matrix.as_str(), "grid-3x3"),
                "signature" => (labels.kind_signature.as_str(), "pen-tool"),
                "calculated" => (labels.kind_calculated.as_str(), "ruler"),
                other => (other, "help-circle"),
            };
            (kind.to_string(), label.into(), icon.into())
        })
        .collect();
    for row in question_kind_registry(contributions).kinds {
        let contribution = row.contribution;
        kinds.push((contribution.question_kind, contribution.label.resolve(view.terminology, view.locale).to_string(), IconName::from(contribution.icon_id.as_str())));
    }
    kinds
}
/// 🗂️ The palette group of a kind, in the order the catalogue shows the groups.
pub fn kind_group(kind: &str) -> usize {
    match kind {
        "text" | "longText" | "email" | "url" | "phone" => 0,
        "single" | "multi" | "boolean" | "ranking" | "matrix" => 1,
        "number" | "slider" | "rating" | "scale" | "vector" | "calculated" => 2,
        "date" | "time" | "dateTime" => 3,
        "image" | "file" | "color" | "signature" => 4,
        "note" => 5,
        _ => 6,
    }
}

/// 🗂️ Every offered kind under its localized group heading; groups are consecutive and never empty.
pub fn grouped_catalogue(contributions: &[ProgramContributionEntry], view: &semio_plugin::ViewModel) -> Vec<(usize, String, Vec<(String, String, IconName)>)> {
    let labels = forms_play_labels(view);
    let names = [&labels.group_text, &labels.group_choice, &labels.group_number, &labels.group_date, &labels.group_media, &labels.group_content, &labels.group_extensions];
    let kinds = catalogue_kinds(contributions, view);
    names.iter().enumerate().filter_map(|(group, name)| {
        let members: Vec<_> = kinds.iter().filter(|(kind, _, _)| kind_group(kind) == group).cloned().collect();
        (!members.is_empty()).then(|| (group, name.as_str().to_owned(), members))
    }).collect()
}
//#endregion 🔖️Contributions

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
