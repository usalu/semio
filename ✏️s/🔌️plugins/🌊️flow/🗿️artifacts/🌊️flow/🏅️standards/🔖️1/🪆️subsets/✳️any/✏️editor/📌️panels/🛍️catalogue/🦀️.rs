//! 🛍️ Flow play app panel — the catalogue: draggable widget/operator palette.

use crate::editor::flow::modes::edit::windows::main::config::FlowMainWindowConfig;
use crate::editor::flow::host::catalogue_sections;
use crate::editor::flow::terminology::FlowPlayLabels;
use crate::editor::flow::editor_vocabulary::{flow_action, ui_value_map, ui_value_text};
use semio_ui_contract::Label;
use semio_plugin::tree_item_desc;
use semio_plugin::tree_item_with_action_draggable;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Locale;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

/// 🏷️ Converts catalogue/section titles into the panel builder's `Label`.
fn ui_label(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<Label> {
    Label::try_from(value.as_ref().to_string()).map_err(|error| PluginAssemblyError::new("ui.catalogue", error))
}

#[path = "📞️functions/🦀️.rs"]
mod functions;
#[path = "📋️templates/🦀️.rs"]
mod templates;

//#region 🔖️Constants
pub const FLOW_PLAY_BODY_CATALOGUE: &str = "flow.play.catalogue";
/// 🖱️ MIME key `tree_item_with_action_draggable` reads its drag payload under — see
/// [`flow_widget_drag_json`].
pub const FLOW_WIDGET_DRAG_MIME: &str = "application/x-flow-widget";
//#endregion 🔖️Constants

//#region 🔖️WidgetDescriptors
/// 🪢️ Wraps a widget descriptor into the `{mime: payload}` JSON shape `tree_item_with_action_draggable`
/// expects for its drag-data map.
pub fn flow_widget_drag_json(descriptor: &semio_framework_pack_json::Value) -> semio_framework_pack_json::Value {
    semio_framework_pack_json::object([(FLOW_WIDGET_DRAG_MIME.to_string(), semio_framework_pack_json::Value::String(descriptor.to_string()))])
}
//#endregion 🔖️WidgetDescriptors

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_CATALOGUE_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"),
        group: PanelGroup::Workbench,
        body_key: Some(FLOW_PLAY_BODY_CATALOGUE.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
pub fn render(config: &FlowMainWindowConfig, labels: &FlowPlayLabels, locale: Locale, windows: &TreeWindows<'_>, widgets: &[semio_framework_artifact_flow_flow::Widget]) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let catalogue = catalogue_sections(&config.catalogue_sections_json);
    let sections = catalogue.as_array().ok_or_else(|| PluginAssemblyError::new("ui.catalogue", "flow catalogue root must be an array"))?;
    if sections.is_empty() {
        return Err(PluginAssemblyError::new("ui.catalogue", "flow catalogue must contain at least one section"));
    }
    let surfaces = flow::catalogue::flow_text_surfaces();
    let translation = |operator: &str| surfaces.iter().find_map(|surface| surface.translations.get(operator));
    let operators: HashMap<String, _> = flow::flow_operator_catalogue_records().into_iter().map(|record| (record.id.clone(), record)).collect();
    let mut builder = PanelTreeBuilder::new("flow-play-catalogue")?;
    for section in sections {
        let id = section.get("id").and_then(Value::as_str).ok_or_else(|| PluginAssemblyError::new("ui.catalogue", "flow catalogue section id is required"))?;
        let title = section.get("title").and_then(Value::as_str).unwrap_or(id);
        let entries = section.get("items").and_then(Value::as_array).ok_or_else(|| PluginAssemblyError::new("ui.catalogue", "flow catalogue section items are required"))?;
        let groups = entries.iter().filter_map(|entry| entry.get("neuronKind").and_then(Value::as_str)).filter_map(|operator| translation(operator).and_then(|translation| translation.group.as_ref())).map(|group| localized(group, locale));
        let title = translation(&format!("section:{id}")).and_then(|words| words.name.as_ref()).map_or_else(|| shared_title(groups, title), |name| localized(name, locale));
        builder = builder.window_section(windows, &format!("flow-play-catalogue.{id}"), Some(ui_label(title)?), true, entries, |entry| {
            let kind = entry.get("kind").and_then(Value::as_str).ok_or_else(|| PluginAssemblyError::new("ui.catalogue", "flow catalogue item kind is required"))?;
            let neuron_kind = (kind == "neuron").then(|| entry.get("neuronKind").and_then(Value::as_str)).flatten();
            let given = |key: &str| entry.get(key).and_then(Value::as_str);
            let key = neuron_kind.map(str::to_string).or_else(|| given("format").map(|format| format!("{kind}:{format}"))).unwrap_or_else(|| kind.to_string());
            let words = translation(&key);
            let label = match words.and_then(|words| words.name.as_ref()) {
                Some(name) => localized(name, locale),
                None => entry.get("name").or_else(|| entry.get("abbreviation")).and_then(Value::as_str).unwrap_or(kind),
            };
            let mut descriptor = vec![("kind".to_string(), semio_framework_pack_json::Value::String(kind.to_string()))];
            let mut args = Vec::new();
            for name in ["action", "format"] {
                if let Some(value) = given(name) {
                    descriptor.push((name.to_string(), semio_framework_pack_json::Value::String(value.to_string())));
                    args.push((name, ui_value_text(value)?));
                }
            }
            args.push(("kind", ui_value_text(kind)?));
            if let Some(neuron_kind) = neuron_kind {
                descriptor.push(("neuronKind".to_string(), semio_framework_pack_json::Value::String(neuron_kind.to_string())));
                args.push(("neuronKind", ui_value_text(neuron_kind)?));
            }
            let descriptor = semio_framework_pack_json::object(descriptor);
            let action_args = ui_value_map(args)?;
            let channels = words.map(|words| &words.channels);
            let signature = neuron_kind.and_then(|operator| operators.get(operator)).map(|record| operator_signature(record.inputs.iter().map(|channel| channel.name.as_str()), record.outputs.iter().map(|channel| channel.name.as_str()), channels, locale));
            let summary = signature.or_else(|| words.and_then(|words| words.summary.as_ref()).map(|summary| localized(summary, locale).to_string()));
            tree_item_with_action_draggable(format!("flow-play-catalogue.{id}.{kind}.{label}"), label, summary, flow_action("addWidget", Some(action_args))?, &flow_widget_drag_json(&descriptor))
        })?;
    }
    let builder = functions::append_function_section(builder, widgets, locale, windows)?;
    let builder = templates::append_template_section(builder, locale, windows)?;
    append_problem_section(builder, labels, locale, windows)?.build()
}

/// 🌐️ An extension's own text in the interface language.
fn localized(text: &flow::FlowText, locale: Locale) -> &str {
    match locale {
        Locale::En => &text.en,
        Locale::De => &text.de,
    }
}

/// 🗂️ The group name every translated operator of a section agrees on, else the section's own title.
fn shared_title<'a>(mut groups: impl Iterator<Item = &'a str>, title: &'a str) -> &'a str {
    match groups.next() {
        Some(first) if groups.all(|group| group == first) => first,
        _ => title,
    }
}

/// 🔌️ An operator's channels as `inputs → outputs`, each by the extension's own name in the interface language.
fn operator_signature<'a>(inputs: impl Iterator<Item = &'a str>, outputs: impl Iterator<Item = &'a str>, channels: Option<&BTreeMap<String, flow::FlowText>>, locale: Locale) -> String {
    let name = |channel: &str| if channel == "*" { "…".to_string() } else { channels.and_then(|channels| channels.get(channel)).map_or_else(|| channel.to_string(), |text| localized(text, locale).to_string()) };
    format!("{} → {}", inputs.map(name).collect::<Vec<_>>().join(", "), outputs.map(name).collect::<Vec<_>>().join(", "))
}

/// 🩺️ One row per contribution the extension registry left out, so a missing operator says why.
fn append_problem_section(builder: PanelTreeBuilder, labels: &FlowPlayLabels, locale: Locale, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<PanelTreeBuilder> {
    let diagnostics = flow::flow_extension_diagnostics();
    if diagnostics.is_empty() {
        return Ok(builder);
    }
    let rows: Vec<_> = diagnostics.iter().enumerate().collect();
    builder.window_section(windows, "flow-play-extensions.problems", Some(ui_label(labels.extension_problems.as_str())?), true, &rows, |(index, diagnostic)| {
        tree_item_desc(format!("flow-play-extensions.problem.{index}"), diagnostic.extension_id.as_str(), Some(localized(&diagnostic.message, locale).to_string()))
    })
}

//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
