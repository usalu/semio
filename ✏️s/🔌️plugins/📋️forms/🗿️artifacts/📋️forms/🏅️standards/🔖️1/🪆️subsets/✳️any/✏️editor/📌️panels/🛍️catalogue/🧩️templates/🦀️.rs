//! 🧩️ The catalogue's template rows: each opens to its pages, questions and kinds before anything is replaced.

use crate::editor::forms::support::{forms_action, ui_admit, ui_label, ui_text_value, ui_value_bool, ui_value_map, ui_value_text};
use crate::editor::forms::terminology::FormsLabels;
use crate::templates::FormsTemplate;
use crate::{FormQuestion, FormStep};
use semio_plugin::{tree_window_item, ActionId, BuiltNode, Buildable, HasBase, IconName, TreeWindows, UiAssemblyResult, UiValue, ViewModel};
use semio_ui_contract as ui;

/// 🪪️ Everything one template row needs from the render it belongs to.
pub struct TemplateRows<'a, 'w> {
    pub view: &'a ViewModel,
    pub windows: &'a TreeWindows<'w>,
    pub labels: &'a FormsLabels,
    pub kinds: &'a [(String, String, IconName)],
    pub has_questions: bool,
}

enum Row<'a> {
    Page(&'a FormStep),
    Use,
}

fn item(id: &str, label: &str, description: Option<&str>, action: Option<(ActionId, Option<UiValue>)>) -> UiAssemblyResult<ui::TreeItemBuilder> {
    let mut builder = ui_admit(ui::tree_item(ui_label(label)?).try_id(id))?;
    if let Some(description) = description { builder = builder.description(ui_text_value(description)?); }
    if let Some(action) = action { builder = builder.target(semio_plugin::activation_target(action)?); }
    Ok(builder)
}

impl TemplateRows<'_, '_> {
    fn use_action(&self, template: &FormsTemplate, replace: bool) -> UiAssemblyResult<(ActionId, Option<UiValue>)> {
        let mut args = vec![("exampleId", ui_value_text(template.id)?), ("language", ui_value_text(self.view.locale.as_str())?)];
        if replace { args.push(("replace", ui_value_bool(true))); }
        forms_action("setActiveExample", Some(ui_value_map(args)?))
    }

    fn question(&self, page: &str, question: &FormQuestion) -> UiAssemblyResult<BuiltNode> {
        let kind = self.kinds.iter().find(|(kind, _, _)| *kind == question.kind).map_or(question.kind.as_str(), |(_, label, _)| label.as_str());
        ui_admit(item(&format!("{page}.{}", question.id), &question.label, Some(kind), None)?.try_build())
    }

    /// 🧩️ One template: activating it applies it to an empty form; its last child uses it, replacing what the form holds.
    pub fn row(&self, template: &FormsTemplate) -> UiAssemblyResult<BuiltNode> {
        let id = format!("forms-play-catalogue.template.{}", template.id);
        let steps = &template.definition.steps;
        let questions: usize = steps.iter().map(|step| step.blocks.len()).sum();
        let summary = format!("{} {} · {questions} {}", steps.len(), self.labels.template_pages.as_str(), self.labels.questions.as_str());
        let apply = if self.has_questions { None } else { Some(self.use_action(template, false)?) };
        let rows: Vec<Row<'_>> = steps.iter().map(Row::Page).chain([Row::Use]).collect();
        tree_window_item(self.windows, item(&id, &template.title, Some(&summary), apply)?, &id, false, &rows, |row| match row {
            Row::Page(step) => {
                let page = format!("{id}.page.{}", step.id);
                let summary = format!("{} {}", step.blocks.len(), self.labels.questions.as_str());
                tree_window_item(self.windows, item(&page, &step.title, Some(&summary), None)?, &page, false, &step.blocks, |question| self.question(&page, question))
            }
            Row::Use => {
                let label = if self.has_questions { self.labels.replace_with_template.as_str() } else { self.labels.use_template.as_str() };
                ui_admit(item(&format!("{id}.use"), label, None, Some(self.use_action(template, true)?))?.try_build())
            }
        })
    }
}
