//! 🧩️ The ready-made graphs of the installed extensions as catalogue rows. A row pastes `template:<id>`, so one click is
//! one undo step with fresh ids.

use crate::editor::flow::editor_vocabulary::{flow_action, ui_value_list, ui_value_map, ui_value_number, ui_value_text};
use semio_plugin::{tree_item_with_action, Locale, PanelTreeBuilder, PluginAssemblyError, TreeWindows};
use semio_ui_contract::Label;

const AT: f64 = 120.0;

/// 🗂️ Adds the section of the templates that carry a name, when there is one.
pub(super) fn append_template_section(builder: PanelTreeBuilder, locale: Locale, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<PanelTreeBuilder> {
    let surfaces = flow::catalogue::flow_text_surfaces();
    let rows: Vec<(&str, &str, Option<&str>)> = surfaces
        .iter()
        .flat_map(|surface| surface.templates.iter().map(move |template| (surface, template)))
        .filter_map(|(surface, template)| {
            let words = surface.translations.get(&template.id)?;
            let name = words.name.as_ref()?;
            Some((template.id.as_str(), super::localized(name, locale), words.summary.as_ref().map(|summary| super::localized(summary, locale))))
        })
        .collect();
    if rows.is_empty() {
        return Ok(builder);
    }
    let title = Label::try_from(match locale { Locale::En => "Templates", Locale::De => "Vorlagen" }.to_string()).map_err(|error| PluginAssemblyError::new("ui.catalogue", error))?;
    builder.window_section(windows, "flow-play-catalogue.templates", Some(title), true, &rows, |(id, name, summary)| {
        let paste = ui_value_map([("operation", ui_value_text("paste")?), ("text", ui_value_text(format!("template:{id}"))?), ("x", ui_value_number(AT)), ("y", ui_value_number(AT))])?;
        let args = ui_value_map([("operations", ui_value_list([paste])?)])?;
        tree_item_with_action(format!("flow-play-catalogue.templates.{id}"), *name, summary.map(str::to_string), flow_action("nodeGraphEdit", Some(args))?)
    })
}
