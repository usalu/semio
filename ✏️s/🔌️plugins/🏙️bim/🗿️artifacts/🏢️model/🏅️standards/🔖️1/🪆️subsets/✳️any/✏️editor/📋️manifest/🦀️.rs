//! 📋️ Manifest of the BIM editor: the action argument folding, the keybindings and the app manifest stitch of `create_bim_app`. See [`super`].

use semio_s_artifact_bim_model_gestures::editor::bim::panels::{families as families_panel, classification as classification_panel, properties as properties_panel};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::{diagnostics as diagnostics_panel, library as library_panel};
use semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination as coordination_panel;
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::BIM_MODEL_DIALECT;
use semio_plugin::{ActionArgDef, ActionArgOption};
use semio_framework::{ArgSchema, ReferenceIdType};

pub use semio_s_artifact_bim_model_shell::editor::bim::picks;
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
    let reference = |name: &'static str, pick: fn(&BimLabels) -> semio_ui_locale::LabelText, kinds: &[&str], many: bool| ActionArgDef::with_schema(name, label(pick), ArgSchema::Reference { kinds: kinds.iter().map(|kind| kind.to_string()).collect(), domain: None, granularity: None, many, min_items: None, max_items: None, id_type: ReferenceIdType::String });
    let one = |name: &'static str, pick: fn(&BimLabels) -> semio_ui_locale::LabelText, kind: &str| reference(name, pick, &[kind], false);
    let ids_of = |kind: &str| reference("ids", |labels| labels.arg_entities, &[kind], true);
    let ids = || ids_of(picks::ELEMENT);
    let formats = |formats: &[&str]| ActionArgDef::select("format", label(|labels| labels.arg_format), formats.iter().map(|format| ActionArgOption::new(*format, LocalizedLabel::data(*format))).collect());
    match id {
        "createEntity" => vec![kinds(creatable_kinds()).required(), one("parent", |labels| labels.arg_container, picks::ELEMENT), text("name", |labels| labels.arg_name)],
        "createView" => vec![kinds(create_view::VIEW_KINDS.iter().map(|(kind, name)| ActionArgOption::new(*kind, label(*name))).collect()).required(), reference("parent", |labels| labels.arg_container, &["building", "storey"], false), text("name", |labels| labels.arg_name)],
        "deleteSelection" | "duplicateSelection" | "storeyUp" | "storeyDown" => vec![ids()],
        "clearConditions" => vec![ids_of("space")],
        "flipWalls" => vec![ids_of("wall")],
        "copyToStoreys" => vec![ids(), reference("storeys", |labels| labels.arg_storeys, &["storey"], true), ActionArgDef::select("range", label(|labels| labels.arg_copy_range), [("one", (|labels: &BimLabels| labels.range_one) as fn(&BimLabels) -> semio_ui_locale::LabelText), ("above", |labels| labels.range_above), ("all", |labels| labels.range_all)].into_iter().map(|(value, name)| ActionArgOption::new(value, label(name))).collect())],
        "tagUntagged" => vec![ActionArgDef::select("categories", label(|labels| labels.arg_tag_categories), [("all", (|labels: &BimLabels| labels.category_all) as fn(&BimLabels) -> semio_ui_locale::LabelText), ("doors", |labels| labels.category_doors), ("windows", |labels| labels.category_windows), ("openings", |labels| labels.group_openings), ("walls", |labels| labels.group_walls), ("curtain-walls", |labels| labels.group_curtain_walls), ("columns", |labels| labels.group_columns), ("beams", |labels| labels.group_beams), ("slabs", |labels| labels.group_slabs), ("roofs", |labels| labels.group_roofs), ("stairs", |labels| labels.group_stairs), ("railings", |labels| labels.group_railings), ("spaces", |labels| labels.group_spaces), ("grids", |labels| labels.group_grids)].into_iter().map(|(value, name)| ActionArgOption::new(value, label(name))).collect())],
        "toggleSnap" => vec![ActionArgDef::select("kind", label(|labels| labels.arg_kind), [("endpoint", (|labels: &BimLabels| labels.snap_endpoint) as fn(&BimLabels) -> semio_ui_locale::LabelText), ("intersection", |labels| labels.snap_intersection), ("midpoint", |labels| labels.snap_midpoint), ("opening", |labels| labels.snap_opening), ("perpendicular", |labels| labels.snap_perpendicular), ("grid", |labels| labels.snap_grid), ("edge", |labels| labels.snap_edge), ("face", |labels| labels.snap_face), ("underlay", |labels| labels.snap_underlay), ("extension", |labels| labels.snap_extension), ("orthogonal", |labels| labels.snap_orthogonal)].into_iter().map(|(value, name)| ActionArgOption::new(value, label(name))).collect()).required()],
        "flipOpenings" => vec![ids_of("opening"), ActionArgDef::select("axis", label(|labels| labels.arg_flip_axis), [("hand", (|labels: &BimLabels| labels.field_flip_hand) as fn(&BimLabels) -> semio_ui_locale::LabelText), ("facing", |labels| labels.field_flip_facing)].into_iter().map(|(value, name)| ActionArgOption::new(value, label(name))).collect())],
        "applyConditions" => vec![ids_of("space"), one("source", |labels| labels.arg_source_space, "space")],
        "renameEntity" => vec![one("id", |labels| labels.arg_entity, picks::ANY).required(), text("name", |labels| labels.arg_name).required()],
        "setField" => vec![ids(), text("field", |labels| labels.arg_parameter).required(), text("value", |labels| labels.arg_value).required()],
        "setView" => vec![text("field", |labels| labels.arg_setting).required(), text("value", |labels| labels.arg_value)],
        "setToolOption" => vec![text("tool", |labels| labels.arg_tool).required(), text("option", |labels| labels.arg_setting).required(), text("value", |labels| labels.arg_value)],
        "editFamily" => vec![one("id", |labels| labels.arg_entity, "family").required(), text("part", |labels| labels.arg_part).required(), text("op", |labels| labels.arg_operation).required(), text("key", |labels| labels.arg_key), text("value", |labels| labels.arg_value)],
        "editSchedule" => vec![one("id", |labels| labels.arg_entity, "schedule").required(), text("part", |labels| labels.arg_part).required(), text("op", |labels| labels.arg_operation).required(), text("key", |labels| labels.arg_key), text("value", |labels| labels.arg_value)],
        "placeComponent" | "openFamily" => vec![one("family", |labels| labels.arg_family, "family").required()],
        "searchFamilies" => vec![text("query", |labels| labels.arg_query), text("category", |labels| labels.field_category)],
        "setOverride" => vec![one("component", |labels| labels.arg_component, "component").required(), text("name", |labels| labels.arg_parameter).required(), text("value", |labels| labels.arg_value)],
        "splitWall" => vec![ids_of("wall"), text("at", |labels| labels.arg_fraction)],
        "placeGridColumns" => vec![ids_of("grid"), one("storey", |labels| labels.arg_container, "storey")],
        "joinWalls" | "unjoinWalls" | "detachWalls" => vec![ids_of("wall")],
        "attachWallBases" => vec![ids_of("wall"), one("target", |labels| labels.arg_target, "slab")],
        "attachWalls" => vec![ids_of("wall"), reference("target", |labels| labels.arg_target, &["roof", "slab", "ceiling"], false)],
        "setProperty" => vec![ids(), text("pset", |labels| labels.arg_property_set), text("property", |labels| labels.arg_property), text("value", |labels| labels.arg_value).required()],
        "removeProperty" => vec![ids(), text("pset", |labels| labels.arg_property_set).required(), text("property", |labels| labels.arg_property).required()],
        "selectFindings" => vec![ids()],
        "viewClash" => vec![one("first", |labels| labels.arg_first, picks::ELEMENT).required(), one("second", |labels| labels.arg_second, picks::ELEMENT).required(), text("mode", |labels| labels.arg_clash_mode)],
        "raiseIssue" => vec![one("set", |labels| labels.arg_clash_set, "clash-set"), one("first", |labels| labels.arg_first, picks::ELEMENT).required(), one("second", |labels| labels.arg_second, picks::ELEMENT).required()],
        "captureViewpoint" | "restoreViewpoint" => vec![one("issue", |labels| labels.arg_issue, "issue").required()],
        "removeClassification" => vec![ids(), one("system", |labels| labels.arg_classification_system, "classification-system").required()],
        "setClassification" => vec![ids(), one("system", |labels| labels.arg_classification_system, "classification-system").required(), one("code", |labels| labels.arg_classification_code, picks::CLASSIFICATION_CODE).required()],
        "applyTemplate" => vec![ids(), one("template", |labels| labels.arg_template, "property-template").required()],
        "editTemplate" => vec![one("id", |labels| labels.arg_entity, "property-template").required(), text("op", |labels| labels.arg_operation).required(), text("index", |labels| labels.arg_index), text("field", |labels| labels.arg_parameter), text("value", |labels| labels.arg_value)],
        "editClassification" => vec![one("id", |labels| labels.arg_entity, "classification-system").required(), text("op", |labels| labels.arg_operation).required(), text("code", |labels| labels.arg_classification_code), text("title", |labels| labels.arg_classification_title), one("parent", |labels| labels.arg_parent, picks::CLASSIFICATION_CODE)],
        "searchClassification" => vec![one("system", |labels| labels.arg_classification_system, "classification-system").required(), text("query", |labels| labels.arg_query)],
        "placeElements" => vec![ids(), text("at", |labels| labels.arg_position).required()],
        "importIssues" => {
            use semio_s_artifact_bim_model_commands::editor::bim::commands::import_issues::{ACCEPT, MAXIMUM_BYTES, MEDIA_TYPE};
            let hidden = |mut declared: ActionArgDef| {
                declared.presentation = Some(semio_framework::ArgPresentation::Hidden);
                declared
            };
            vec![
                hidden(ActionArgDef::text("fileAccept", LocalizedLabel::native("Accepted files", "Angenommene Dateien")).default_value(&ACCEPT.to_string())),
                hidden(ActionArgDef::text("fileMediaType", LocalizedLabel::native("Media type", "Medientyp")).default_value(&MEDIA_TYPE.to_string())),
                hidden(ActionArgDef::number("fileMaximumBytes", LocalizedLabel::native("Largest file in bytes", "Größte Datei in Byte")).default_value(&MAXIMUM_BYTES)),
            ]
        }
        "exportModel" => vec![formats(crate::editor::bim::commands::export_model::FORMATS)],
        "exportSheets" => vec![formats(&["pdf", "svg"]), one("sheet", |labels| labels.arg_sheet, "sheet")],
        "exportScheduleCsv" => vec![one("id", |labels| labels.arg_entity, "schedule")],
        "engagementInput" | "engagementSubmit" => vec![text("value", |labels| labels.arg_typed_line)],
        _ => Vec::new(),
    }
}

/// 🗂️ The whole-artifact verbs, each with its footer category: they need no window, so they are declared as commands, not as window actions.
pub const ARTIFACT_COMMAND_CATEGORIES: &[(&str, &str)] = &[
    ("createEntity", "document"), ("deleteSelection", "document"), ("renameEntity", "document"), ("setField", "document"), ("editFamily", "document"), ("editSchedule", "document"), ("setOverride", "document"),
    ("flipWalls", "document"), ("pasteInPlace", "document"), ("duplicateSelection", "document"), ("groupSelection", "document"), ("ungroupSelection", "document"), ("removeFromGroup", "document"), ("copyToStoreys", "document"), ("tagUntagged", "document"), ("flipOpenings", "document"), ("attachWalls", "document"), ("joinWalls", "document"), ("unjoinWalls", "document"), ("attachWallBases", "document"), ("detachWalls", "document"), ("storeyUp", "document"), ("storeyDown", "document"), ("splitWall", "document"), ("setProperty", "document"), ("removeProperty", "document"),
    ("setClassification", "document"), ("removeClassification", "document"), ("applyTemplate", "document"), ("editTemplate", "document"), ("editClassification", "document"), ("placeElements", "document"),
    ("raiseIssue", "document"), ("importIssues", "transfer"), ("importModel", "transfer"), ("applyConditions", "document"), ("clearConditions", "document"), ("analyseModel", "document"), ("exportModel", "transfer"), ("exportSheets", "transfer"),
];

/// 🎀️ The rail section and menu of every window action, by the shell's ribbon category ids.
/// @see ../../../../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/📋️context-menu/🟦️.ts
pub const ACTION_CATEGORIES: &[(&str, &[&str])] = &[
    ("tools", &["armSelect", "armMeasure", "armMatch", "placeComponent", "setToolOption", "toggleSnap", "engagementInput", "engagementSubmit", "canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick", "canvasCommitDraft", "canvasEscape", "worldPointerDown", "worldPointerMove", "worldPointerUp", "gestureTurn", "gestureTurnBack", "gestureQuarter", "gestureMirror", "gestureNext", "gesturePrevious", "gestureRaise", "gestureLower", "gestureBack", "gestureSystem", "cursorLeft", "cursorRight", "cursorUp", "cursorDown", "cursorLeftFar", "cursorRightFar", "cursorUpFar", "cursorDownFar", "cursorPlace"]),
    ("create", &["createView", "placeGridColumns", "armWall", "armWallArc", "armCurtainWall", "armColumn", "armBeam", "armBeamArc", "armSupport", "armLoadPoint", "armLoadLine", "armLoadArea", "armCurtainGrid", "armCurtainCell", "armSlab", "armSlabWalls", "armRoof", "armCeiling", "armCeilingSpace", "armWindow", "armDoor", "armOpening", "armStair", "armRailing", "armRamp", "armComponent", "armRoute", "armSpace", "armGrid", "armDimension", "armTag", "armTextNote", "armLeader", "armSweep", "armDrawSection", "armDrawElevation", "armViewport"]),
    ("transform", &["armColumnTilt", "armMove", "armRotate", "armSplitWall", "armCopy", "armMirror", "armArray", "armArrayRadial", "armOffset", "armTrim", "armExtend", "armAlign", "armSplit", "armCorner", "armFillet", "armPaste"]),
    ("view", &["setView", "setCamera", "openFamily", "searchFamilies", "searchClassification", "isolateElements", "hideElements", "showAllElements", "viewStoreyUp", "viewStoreyDown", "viewClash", "captureViewpoint", "restoreViewpoint"]),
    ("selection", &["selectPlaced", "selectSimilar", "selectFindings", "enterGroup", "leaveGroup"]),
    ("export", &["exportScheduleCsv"]),
];

/// ⌨️ The keys of the commands that are no utility: history, the delete keys and the wall flip.
pub const COMMAND_KEYBINDINGS: &[(&str, &str)] = &[("mod+z", "undo"), ("mod+shift+z", "redo"), ("delete", "deleteSelection"), ("backspace", "deleteSelection"), ("shift+f", "flipWalls"), ("mod+shift+v", "pasteInPlace"), ("mod+d", "duplicateSelection"), ("mod+g", "groupSelection"), ("mod+shift+g", "ungroupSelection"), ("mod+a", "selectPlaced"), ("shift+a", "selectSimilar"), ("alt+g", "tagUntagged"), ("h", "hideElements"), ("j", "isolateElements"), ("shift+j", "showAllElements"), ("pageup", "viewStoreyUp"), ("pagedown", "viewStoreyDown"), ("shift+r", "attachWalls"), ("shift+o", "joinWalls"), ("alt+o", "unjoinWalls"), ("alt+arrowup", "storeyUp"), ("alt+arrowdown", "storeyDown"), ("shift+h", "applyConditions"), ("alt+h", "clearConditions")];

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
        let category = ACTION_CATEGORIES.iter().find(|(_, ids)| ids.contains(&id.as_str())).map(|(category, _)| category.to_string());
        let described = ActionDefinition { in_palette: !pointer, category, ..action.with_args(bim_action_args(&id)) };
        builder = builder.action_with(described).action_interactive_job(&id, InteractiveJobClassification::Migrated);
        if pointer {
            builder = builder.action_audience(&id, semio_plugin::CapabilityAudience::Input);
        }
    }
    for verb in ["deleteSelection", "exportModel", "exportSheets", "exportScheduleCsv"] {
        builder = builder.action_destructive(verb);
    }
    for (keys, action) in all_keybindings() {
        builder = builder.keybinding(keys, action);
    }
    builder.build_definition()
}
//#endregion 🔖️Manifest
