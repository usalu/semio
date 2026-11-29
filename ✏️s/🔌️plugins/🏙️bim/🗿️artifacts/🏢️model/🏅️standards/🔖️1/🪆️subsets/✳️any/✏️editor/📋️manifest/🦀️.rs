//! 📋️ Manifest of the BIM editor: the action argument folding, the keybindings and the app manifest stitch of `create_bim_app`. See [`super`].

use semio_s_artifact_bim_model_gestures::editor::bim::panels::{families as families_panel, classification as classification_panel, properties as properties_panel};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::{diagnostics as diagnostics_panel, library as library_panel};
use semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination as coordination_panel;
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::BIM_MODEL_DIALECT;
use semio_plugin::{ActionArgDef, ActionArgOption};
use semio_s_artifact_bim_model_coordination::editor::bim::commands::create_view;
use semio_plugin::{PanelGroup, PanelTabDefinition, PanelTabKind, FRAMEWORK_PANEL_TAB_CATALOGUE_ID, FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, FRAMEWORK_PANEL_TAB_INSPECTION_ID, FRAMEWORK_PANEL_TAB_INSPECTION_LABEL};
use semio_plugin::{ActionDefinition, CommandDefinition};
use semio_plugin::Editor;
use semio_plugin::InteractiveJobClassification;
use semio_ui_locale::LocalizedLabel;
use crate::editor::bim::*;

//#region 🔖️Manifest
/// 🏗️ The kinds `createEntity` offers as its choice: every creatable kind that is no library kind, labelled in both languages.
fn creatable_kinds() -> Vec<ActionArgOption> {
    semio_s_artifact_bim_model_entities::editor::bim::entities::ENTITIES.iter().filter(|row| !row.library && row.create.is_some()).map(|row| ActionArgOption::new(row.kind, BimLabels::localized(row.label))).collect()
}

fn bim_action_args(id: &str) -> Vec<ActionArgDef> {
    let label = BimLabels::localized;
    let text = |name: &'static str, pick: fn(&BimLabels) -> semio_ui_locale::LabelText| ActionArgDef::text(name, label(pick));
    let kinds = |options: Vec<ActionArgOption>| ActionArgDef::select("kind", label(|labels| labels.arg_kind), options);
    let ids = || ActionArgDef::text_list("ids", label(|labels| labels.arg_entities));
    match id {
        "createEntity" => vec![kinds(creatable_kinds()).required(), text("parent", |labels| labels.arg_container), text("name", |labels| labels.arg_name)],
        "createView" => vec![kinds(create_view::VIEW_KINDS.iter().map(|(kind, name)| ActionArgOption::new(*kind, label(*name))).collect()).required(), text("parent", |labels| labels.arg_container), text("name", |labels| labels.arg_name)],
        "deleteSelection" | "flipWalls" | "storeyUp" | "storeyDown" | "clearConditions" => vec![ids()],
        "applyConditions" => vec![ids(), text("source", |labels| labels.arg_source_space)],
        "renameEntity" => vec![text("id", |labels| labels.arg_entity).required(), text("name", |labels| labels.arg_name).required()],
        "setField" => vec![ids(), text("field", |labels| labels.arg_parameter).required(), text("value", |labels| labels.arg_value).required()],
        "setView" => vec![text("field", |labels| labels.arg_setting).required(), text("value", |labels| labels.arg_value)],
        "editFamily" => vec![text("id", |labels| labels.arg_entity).required(), text("part", |labels| labels.arg_part).required(), text("op", |labels| labels.arg_operation).required(), text("key", |labels| labels.arg_key), text("value", |labels| labels.arg_value)],
        "editSchedule" => vec![text("id", |labels| labels.arg_entity).required(), text("part", |labels| labels.arg_part).required(), text("op", |labels| labels.arg_operation).required(), text("key", |labels| labels.arg_key), text("value", |labels| labels.arg_value)],
        "placeComponent" | "openFamily" => vec![text("family", |labels| labels.arg_family).required()],
        "searchFamilies" => vec![text("query", |labels| labels.arg_query), text("category", |labels| labels.field_category)],
        "setOverride" => vec![text("component", |labels| labels.arg_component).required(), text("name", |labels| labels.arg_parameter).required(), text("value", |labels| labels.arg_value)],
        "splitWall" => vec![ids(), text("at", |labels| labels.arg_fraction)],
        "placeGridColumns" => vec![ids(), text("storey", |labels| labels.arg_container)],
        "attachWalls" => vec![ids(), text("target", |labels| labels.arg_target)],
        "setProperty" => vec![ids(), text("pset", |labels| labels.arg_property_set), text("property", |labels| labels.arg_property), text("value", |labels| labels.arg_value).required()],
        "removeProperty" => vec![ids(), text("pset", |labels| labels.arg_property_set).required(), text("property", |labels| labels.arg_property).required()],
        "selectFindings" => vec![ids()],
        "viewClash" => vec![text("first", |labels| labels.arg_first).required(), text("second", |labels| labels.arg_second).required(), text("mode", |labels| labels.arg_clash_mode)],
        "raiseIssue" => vec![text("set", |labels| labels.arg_clash_set), text("first", |labels| labels.arg_first).required(), text("second", |labels| labels.arg_second).required()],
        "captureViewpoint" | "restoreViewpoint" => vec![text("issue", |labels| labels.arg_issue).required()],
        "removeClassification" => vec![ids(), text("system", |labels| labels.arg_classification_system).required()],
        "setClassification" => vec![ids(), text("system", |labels| labels.arg_classification_system).required(), text("code", |labels| labels.arg_classification_code).required()],
        "applyTemplate" => vec![ids(), text("template", |labels| labels.arg_template).required()],
        "editTemplate" => vec![text("id", |labels| labels.arg_entity).required(), text("op", |labels| labels.arg_operation).required(), text("index", |labels| labels.arg_index), text("field", |labels| labels.arg_parameter), text("value", |labels| labels.arg_value)],
        "editClassification" => vec![text("id", |labels| labels.arg_entity).required(), text("op", |labels| labels.arg_operation).required(), text("code", |labels| labels.arg_classification_code), text("title", |labels| labels.arg_classification_title), text("parent", |labels| labels.arg_parent)],
        "searchClassification" => vec![text("system", |labels| labels.arg_classification_system).required(), text("query", |labels| labels.arg_query)],
        "placeElements" => vec![ids(), text("at", |labels| labels.arg_position).required()],
        "engagementInput" | "engagementSubmit" => vec![text("value", |labels| labels.arg_typed_line)],
        _ => Vec::new(),
    }
}

/// 🗂️ The whole-artifact verbs, each with its footer category: they need no window, so they are declared as commands, not as window actions.
pub const ARTIFACT_COMMAND_CATEGORIES: &[(&str, &str)] = &[
    ("createEntity", "document"), ("deleteSelection", "document"), ("renameEntity", "document"), ("setField", "document"), ("editFamily", "document"), ("editSchedule", "document"), ("setOverride", "document"),
    ("flipWalls", "document"), ("attachWalls", "document"), ("storeyUp", "document"), ("storeyDown", "document"), ("splitWall", "document"), ("setProperty", "document"), ("removeProperty", "document"),
    ("setClassification", "document"), ("removeClassification", "document"), ("applyTemplate", "document"), ("editTemplate", "document"), ("editClassification", "document"), ("placeElements", "document"),
    ("raiseIssue", "document"), ("applyConditions", "document"), ("clearConditions", "document"), ("analyseModel", "document"), ("exportModel", "transfer"), ("exportSheets", "transfer"),
];

/// ⌨️ The keys of the commands that are no utility: history, the delete keys and the wall flip.
pub const COMMAND_KEYBINDINGS: &[(&str, &str)] = &[("mod+z", "undo"), ("mod+shift+z", "redo"), ("delete", "deleteSelection"), ("backspace", "deleteSelection"), ("shift+f", "flipWalls"), ("shift+r", "attachWalls"), ("alt+arrowup", "storeyUp"), ("alt+arrowdown", "storeyDown"), ("shift+h", "applyConditions"), ("alt+h", "clearConditions")];

/// ⌨️ Every keybinding of the editor in registration order: the commands, the utilities and the keys of a gesture in progress. No key is bound twice.
pub fn all_keybindings() -> Vec<(&'static str, &'static str)> {
    COMMAND_KEYBINDINGS.iter().copied().chain(semio_s_artifact_bim_model_kit::editor::bim::utilities::keybindings()).chain(semio_s_artifact_bim_model_gestures::editor::bim::gestures::GESTURE_KEYBINDINGS.iter().copied()).chain(semio_s_artifact_bim_model_gestures::editor::bim::commands::gesture_keys::KEYBINDINGS.iter().copied()).collect()
}

/// 🗂️ One framework-predefined panel tab whose nested tabs carry the editor's unique panel ids.
fn framework_panel_tab(id: &str, label: LocalizedLabel, group: PanelGroup, children: Vec<PanelTabDefinition>) -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(id.into()), label, group, body_key: None, children }
}

/// 🧱️ The editor manifest: one definition per taxonomy node.
pub fn create_bim_app() -> semio_plugin::AppDefinition {
    let mut builder = Editor::builder(BIM_MODEL_DIALECT)
        .document(["semio", "bim"])
        .artifact_kind(semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::artifact_kind())
        .icon_id("building")
        .mode_def(semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::definition())
        .default_mode_id(semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::BIM_EDIT_MODE_EDIT)
        .window_kind_def(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::definition())
        .window_kind_def(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::definition())
        .window_kind_def(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::definition())
        .window_kind_def(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::definition())
        .window_kind_def(semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::windows::family::definition())
        .window_kind_def(semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::windows::family::view_definition())
        .window_kind_def(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::definition())
        .default_layout(semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::layout())
        .panel_tab_def(semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::outliner::definition())
        .panel_tab_def(framework_panel_tab(
            FRAMEWORK_PANEL_TAB_CATALOGUE_ID,
            LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"),
            PanelGroup::Workbench,
            vec![library_panel::definition(), families_panel::definition(), classification_panel::definition()],
        ))
        .panel_tab_def(framework_panel_tab(
            FRAMEWORK_PANEL_TAB_INSPECTION_ID,
            LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
            PanelGroup::Details,
            vec![
                properties_panel::definition(),
                diagnostics_panel::definition(),
                semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::options::definition(),
                coordination_panel::clashes_definition(),
                coordination_panel::rules_definition(),
                coordination_panel::issues_definition(),
            ],
        ))
        .io(bim_io());
    for definition in semio_s_artifact_bim_model_interaction::editor::bim::interaction::definitions() {
        builder = builder.interaction(definition);
    }
    for utility in semio_s_artifact_bim_model_kit::editor::bim::utilities::definitions() {
        builder = builder.utility(utility);
    }
    for action in command_actions() {
        let id = action.id.clone();
        if let Some((_, category)) = ARTIFACT_COMMAND_CATEGORIES.iter().find(|(verb, _)| *verb == id) {
            let mut command = CommandDefinition::new(id.clone(), action.label.clone(), *category, "box", action.kind).with_args(bim_action_args(&id));
            command.semantics.description = action.semantics.description.clone();
            builder = builder.command(command).action_interactive_job(&id, InteractiveJobClassification::Migrated);
            continue;
        }
        let pointer = semio_s_artifact_bim_model_gestures::editor::bim::gestures::POINTER_COMMAND_IDS.contains(&id.as_str());
        let described = ActionDefinition { in_palette: !pointer, ..action.with_args(bim_action_args(&id)) };
        builder = builder.action_with(described).action_interactive_job(&id, InteractiveJobClassification::Migrated);
        if pointer {
            builder = builder.action_audience(&id, semio_plugin::CapabilityAudience::Input);
        }
    }
    builder = builder.action_destructive("deleteSelection");
    for (keys, action) in all_keybindings() {
        builder = builder.keybinding(keys, action);
    }
    builder.build_definition()
}
//#endregion 🔖️Manifest
