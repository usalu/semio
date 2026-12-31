//! ⚙️ Remodeling play app panel — the Parameters tab: every reconstruction setting with its current value, edited in
//! place; each control changes its one setting through the group's `setXParams` command.

use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::{remodeling_action, ui_label, ui_value_text};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::params::{matching_preset, param_value, presets, ParamControl, ParamField, ParamGroup, PARAM_GROUPS};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ReconstructionParams;
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase, HasChildren, InputKind};
use semio_plugin::Trigger;
use semio_ui_locale::{Locale, Terminology};
use semio_ui_contract as ui;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;

//#region 🔖️Constants
pub const REMODELING_PANEL_PARAMETERS_ID: &str = "remodeling.parameters";
pub const REMODELING_PLAY_BODY_PARAMETERS: &str = "remodeling.play.parameters";
/// 🌱️ The one settings group that is open at first; every other one is for advanced use.
const BASIC_GROUP: &str = "ingest";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(REMODELING_PANEL_PARAMETERS_ID.into()),
        label: LocalizedLabel::native("Parameters", "Parameter"),
        group: PanelGroup::Details,
        body_key: Some(REMODELING_PLAY_BODY_PARAMETERS.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🎛️ The control of one setting, showing the document's value; a change sends exactly this setting to its command.
fn control(params: &ReconstructionParams, group: &ParamGroup, field: &ParamField, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let row = format!("remodeling-parameters.{}.{}", group.record, field.id);
    let label = localized(field.en, field.de, locale);
    let value = param_value(params, group, field);
    let number = value.as_f64().map(|number| number.to_string()).unwrap_or_default();
    let mut args = semio_plugin::UiMapBuilder::try_new().ok_or_else(failed)?;
    args.push("field".into(), ui_value_text(field.id)?).map_err(|_| failed())?;
    let (action, args) = remodeling_action(group.action, Some(semio_plugin::UiValue::Map(args.finish())))?;
    let args = args.ok_or_else(failed)?;
    let id = format!("{row}.control");
    let mut control = match field.control {
        ParamControl::Number { min, max, step, .. } => ui::input(InputKind::Number).value(text(&number)?).min(min).max(max).step(step).try_id(id).map_err(|_| failed())?.try_on_with(Trigger::Change, action, args).map_err(|_| failed())?.try_build().map_err(|_| failed())?,
        ParamControl::Toggle => ui::toggle(value.as_bool().unwrap_or(false)).text(ui_label(&label)?).try_id(id).map_err(|_| failed())?.try_on_with(Trigger::Change, action, args).map_err(|_| failed())?.try_build().map_err(|_| failed())?,
        ParamControl::Choice(choices) => {
            let current = value.as_str().map(str::to_string).unwrap_or(number);
            let mut select = ui::select(text(&current)?).try_id(id).map_err(|_| failed())?;
            for choice in choices {
                select = select.try_item(text(choice.id)?, ui_label(&localized(choice.en, choice.de, locale))?).map_err(|_| failed())?;
            }
            select.try_on_with(Trigger::Change, action, args).map_err(|_| failed())?.try_build().map_err(|_| failed())?
        }
    };
    let help = semio_plugin::UiText::clipped(&localized(field.help_en, field.help_de, locale));
    control.accessibility.label = Some(ui_label(&label)?);
    control.accessibility.description = Some(semio_ui_contract::Label(help.clone()));
    let explained = ui::text(ui_label(help.as_str())?).try_id(format!("{row}.help")).map_err(|_| failed())?.try_build().map_err(|_| failed())?;
    ui::tree_item(ui_label(&label)?).description(help).try_id(row).map_err(|_| failed())?.try_child(control).map_err(|_| failed())?.try_child(explained).map_err(|_| failed())?.try_build().map_err(|_| failed())
}

/// 🎚️ The preset choice above the settings: what the document holds, or "Custom" once a setting differs from all.
fn preset_row(params: &ReconstructionParams, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let label = localized("Preset", "Voreinstellung", locale);
    let matching = matching_preset(params);
    let help = match &matching {
        Some(preset) => localized(&preset.help_en, &preset.help_de, locale),
        None => localized("The settings below were changed one by one. Choosing a preset replaces them.", "Die Parameter unten wurden einzeln geändert. Eine Voreinstellung ersetzt sie.", locale),
    };
    let (action, args) = remodeling_action("applyPreset", Some(semio_plugin::UiValue::Map(semio_plugin::UiMapBuilder::try_new().ok_or_else(failed)?.finish())))?;
    let mut select = ui::select(text(matching.as_ref().map_or("custom", |preset| preset.id.as_str()))?).try_id("remodeling-parameters.preset.control").map_err(|_| failed())?;
    for preset in presets() {
        select = select.try_item(text(&preset.id)?, ui_label(&localized(&preset.en, &preset.de, locale))?).map_err(|_| failed())?;
    }
    if matching.is_none() {
        select = select.try_item(text("custom")?, ui_label(&localized("Custom", "Eigene", locale))?).map_err(|_| failed())?;
    }
    let mut control = select.try_on_with(Trigger::Change, action, args.ok_or_else(failed)?).map_err(|_| failed())?.try_build().map_err(|_| failed())?;
    let help = semio_plugin::UiText::clipped(&help);
    control.accessibility.label = Some(ui_label(&label)?);
    control.accessibility.description = Some(semio_ui_contract::Label(help.clone()));
    ui::tree_item(ui_label(&label)?).description(help).try_id("remodeling-parameters.preset").map_err(|_| failed())?.try_child(control).map_err(|_| failed())?.try_build().map_err(|_| failed())
}

fn localized(en: &str, de: &str, locale: Locale) -> String {
    LocalizedLabel::native(en, de).resolve(Terminology::Native, locale).to_string()
}

fn failed() -> semio_plugin::PluginAssemblyError {
    semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "the parameters panel exceeded a fixed UI capacity")
}

fn text(value: &str) -> UiAssemblyResult<semio_plugin::UiText> {
    semio_plugin::UiText::try_from_str(value).ok_or_else(failed)
}

/// 🪟️ One windowed section per settings group, one labelled control per setting.
pub fn render(scene: &RemodelingSnapshot, locale: Locale, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let mut tree = PanelTreeBuilder::new("remodeling-parameters")?.section("remodeling-parameters.presets", None, true, semio_plugin::ui_node_list([preset_row(&scene.params, locale)])?)?;
    for group in PARAM_GROUPS {
        let basic = group.record == BASIC_GROUP;
        let name = localized(group.en, group.de, locale);
        let title = ui_label(&if basic { name } else { format!("{}: {name}", localized("Advanced", "Erweitert", locale)) })?;
        tree = tree.window_section(windows, &format!("remodeling-parameters.{}", group.record), Some(title), basic, group.fields, |field| control(&scene.params, group, field, locale))?;
    }
    tree.build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
