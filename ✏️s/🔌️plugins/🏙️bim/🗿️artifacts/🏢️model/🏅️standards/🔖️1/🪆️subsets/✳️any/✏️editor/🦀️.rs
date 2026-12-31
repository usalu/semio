//! ✏️ BIM model editor: the `ArtifactEditor` implementation, the command table and the manifest stitch. The editor is a routing table: every command body lives in a `🎮️commands/*`
//! node, every window render in `🎭️modes/✏️edit/🪟️windows/*`, every panel in `📌️panels/*`, derived values in `model_graph::instance`, what an entity kind is in `🧩️entities`. A command only
//! emits mutations (or window config, presence and effects); nothing here applies a diff.

use semio_s_artifact_bim_model_commands::editor::bim::commands::{clipboard_actions, tag_untagged, groups, flip_openings, view_actions, wall_joins, browse_families, set_override, apply_template, conditions, edit_classification, edit_template, search_classification, place_elements, place_grid_columns, remove_classification, remove_property, select_findings, coordinate, import_issues, set_classification, set_property, split_wall};
use semio_s_artifact_bim_model_move_storey::editor::bim::commands::move_storey;
use semio_s_artifact_bim_model_gestures::editor::bim::commands::{gesture_keys, canvas_commit_draft, canvas_escape, delete_selection, engagement_input, engagement_submit, cursor_keys, world_pointer_down, world_pointer_move, world_pointer_up, toggle_snap};
use crate::editor::bim::commands::{analyse_model, export_sheets, canvas_double_click, canvas_pointer_down, canvas_pointer_move, canvas_pointer_up, export_schedule_csv, export_model, import_model};
use semio_s_artifact_bim_model_coordination::editor::bim::commands::{arm_utility, attach_walls, create_entity, create_view, edit_family, edit_schedule, flip_walls, rename_entity, set_camera, set_field, set_tool_option, set_view};
use semio_s_artifact_bim_model_tests::editor::bim::config::app_schema_descriptor;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_entities::editor::bim::entities::kind_holding;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::windows::family;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, schedule, section, sheet, world};
use semio_s_artifact_bim_model_gestures::editor::bim::panels::{families as families_panel, classification as classification_panel, properties as properties_panel};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::{diagnostics as diagnostics_panel, library as library_panel, outliner as outliner_panel};
use semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination as coordination_panel;
use semio_s_artifact_bim_model_tests::editor::bim::presence::{BimPresence, BimPresenceMutation};
use semio_s_artifact_bim_model_tests::editor::bim::terminology::{bim_labels, BimLabels};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::{BIM_MODEL_DIALECT, BIM_MODEL_DOCUMENT_SCHEMA};
use semio_framework::{ToolExecutionContract, ToolFactoryKey, ToolJobFactoryError};
use semio_framework_2d_compute::EngineHandles;
use semio_framework_artifact_reference::Dialect;
use semio_plugin::app::InteractionView;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandInputs, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::ActionArgDef;
use semio_plugin::{PanelGroup, PanelTabDefinition, PanelTabKind, FRAMEWORK_PANEL_TAB_CATALOGUE_ID, FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, FRAMEWORK_PANEL_TAB_INSPECTION_ID, FRAMEWORK_PANEL_TAB_INSPECTION_LABEL};
use semio_plugin::ActionDefinition;
use semio_plugin::ActionKind;
use semio_plugin::AppIo;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::DraftView;
use semio_plugin::DslValue;
use semio_plugin::Editor;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::EphemeralEmit;
use semio_plugin::Fault;
use semio_plugin::InteractiveJobClassification;
use semio_plugin::MediaClass;
use semio_plugin::MediaForm;
use semio_plugin::MediaType;
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfig;
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::TreeWindows;
use semio_plugin::ViewModel;
use semio_plugin::WindowEngagement;
use semio_plugin::WindowMeasure;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use std::collections::HashMap;

#[path = "🎮️commands/🌳️outline-page/🦀️.rs"]
pub mod bim_outline_page;

//#region 🔖️Constants
pub const BIM_EDITOR_APP_ID: &str = "s.bim.model@1/*#editor";
pub const BIM_RETAINED_PAYLOAD_SCHEMA: &str = "bim.model.tool-command.v1";
pub const BIM_BOUNDED_RAW_BYTES: usize = 65_536;
pub const BIM_BOUNDED_WORK_ITEMS: usize = 4_096;
//#endregion 🔖️Constants

//#region 🔖️CommandTable
/// 🧩️ THE command table: `manifest id as wire keyword => payload, [publication lanes]; kind, label, description`, the last two being fields of `BimLabels` (en and de live in the one `app_labels!` block). The command enum, the bounded tool roster, the
/// publication contracts, the bounded-first-step proofs and the manifest actions are all generated from these rows, so a new command is one row here, one payload node and one bridge arm.
macro_rules! bim_command_table {
    ($callback:ident) => {
        $callback! {
            "createEntity" as "create-entity" => create_entity::CreateEntity, [Artifact, WindowConfig]; Mutation, cmd_create_entity, cmd_create_entity_describe;
            "createView" as "create-view" => create_view::CreateView, [Artifact, WindowConfig]; Mutation, cmd_create_view, cmd_create_view_describe;
            "deleteSelection" as "delete-selection" => delete_selection::DeleteSelection, [Artifact, WindowTransient]; Mutation, cmd_delete_selection, cmd_delete_selection_describe;
            "renameEntity" as "rename-entity" => rename_entity::RenameEntity, [Artifact]; Mutation, cmd_rename_entity, cmd_rename_entity_describe;
            "setField" as "set-field" => set_field::SetField, [Artifact]; Mutation, cmd_set_field, cmd_set_field_describe;
            "setView" as "set-view" => set_view::SetView, [WindowConfig, Presence]; View, cmd_set_view, cmd_set_view_describe;
            "setToolOption" as "set-tool-option" => set_tool_option::SetToolOption, [Config]; View, cmd_set_tool_option, cmd_set_tool_option_describe;
            "editFamily" as "edit-family" => edit_family::EditFamily, [Artifact]; Mutation, cmd_edit_family, cmd_edit_family_describe;
            "editSchedule" as "edit-schedule" => edit_schedule::EditSchedule, [Artifact]; Mutation, cmd_edit_schedule, cmd_edit_schedule_describe;
            "exportScheduleCsv" as "export-schedule-csv" => export_schedule_csv::ExportScheduleCsv, [HostOnly]; View, cmd_export_schedule_csv, cmd_export_schedule_csv_describe;
            "analyseModel" as "analyse-model" => analyse_model::AnalyseModel, [HostOnly]; View, cmd_analyse_model, cmd_analyse_model_describe;
            "exportModel" as "export-model" => export_model::ExportModel, [HostOnly]; View, cmd_export_model, cmd_export_model_describe;
            "exportSheets" as "export-sheets" => export_sheets::ExportSheets, [HostOnly]; View, cmd_export_sheets, cmd_export_sheets_describe;
            "armDrawSection" as "arm-draw-section" => arm_utility::ArmDrawSection, [WindowTransient, Presence]; View, cmd_arm_draw_section, cmd_arm_draw_section_describe;
            "armDrawElevation" as "arm-draw-elevation" => arm_utility::ArmDrawElevation, [WindowTransient, Presence]; View, cmd_arm_draw_elevation, cmd_arm_draw_elevation_describe;
            "armViewport" as "arm-viewport" => arm_utility::ArmViewport, [WindowTransient, Presence]; View, cmd_arm_viewport, cmd_arm_viewport_describe;
            "setCamera" as "camera" => set_camera::SetCamera, [WindowConfig, Presence]; View, cmd_set_camera, cmd_set_camera_describe;
            "canvasPointerDown" as "canvas-pointer-down" => canvas_pointer_down::CanvasPointerDown, [Config, Artifact, WindowTransient, Presence]; Mutation, cmd_canvas_pointer_down, cmd_canvas_pointer_down_describe;
            "canvasPointerMove" as "canvas-pointer-move" => canvas_pointer_move::CanvasPointerMove, [Artifact, WindowTransient]; Mutation, cmd_canvas_pointer_move, cmd_canvas_pointer_move_describe;
            "canvasPointerUp" as "canvas-pointer-up" => canvas_pointer_up::CanvasPointerUp, [Config, Artifact, WindowTransient]; Mutation, cmd_canvas_pointer_up, cmd_canvas_pointer_up_describe;
            "canvasDoubleClick" as "canvas-double-click" => canvas_double_click::CanvasDoubleClick, [Config, Artifact, WindowTransient, Presence]; Mutation, cmd_canvas_double_click, cmd_canvas_double_click_describe;
            "canvasCommitDraft" as "canvas-commit-draft" => canvas_commit_draft::CanvasCommitDraft, [Artifact, WindowTransient, Presence]; Mutation, cmd_canvas_commit_draft, cmd_canvas_commit_draft_describe;
            "canvasEscape" as "canvas-escape" => canvas_escape::CanvasEscape, [Config, Artifact, WindowTransient, Presence]; Mutation, cmd_canvas_escape, cmd_canvas_escape_describe;
            "worldPointerDown" as "world-pointer-down" => world_pointer_down::WorldPointerDown, [Config, Artifact, WindowTransient]; Mutation, cmd_world_pointer_down, cmd_world_pointer_down_describe;
            "worldPointerMove" as "world-pointer-move" => world_pointer_move::WorldPointerMove, [Artifact, WindowTransient]; Mutation, cmd_world_pointer_move, cmd_world_pointer_move_describe;
            "toggleSnap" as "toggle-snap" => toggle_snap::ToggleSnap, [Config]; View, cmd_toggle_snap, cmd_toggle_snap_describe;
            "worldPointerUp" as "world-pointer-up" => world_pointer_up::WorldPointerUp, [Config, Artifact, WindowTransient]; Mutation, cmd_world_pointer_up, cmd_world_pointer_up_describe;
            "armSelect" as "arm-select" => arm_utility::ArmSelect, [WindowTransient, Presence]; View, cmd_arm_select, cmd_arm_select_describe;
            "armWall" as "arm-wall" => arm_utility::ArmWall, [WindowTransient, Presence]; View, cmd_arm_wall, cmd_arm_wall_describe;
            "armWallArc" as "arm-wall-arc" => arm_utility::ArmWallArc, [WindowTransient, Presence]; View, cmd_arm_wall_arc, cmd_arm_wall_arc_describe;
            "armCurtainWall" as "arm-curtain-wall" => arm_utility::ArmCurtainWall, [WindowTransient, Presence]; View, cmd_arm_curtain_wall, cmd_arm_curtain_wall_describe;
            "armColumn" as "arm-column" => arm_utility::ArmColumn, [WindowTransient, Presence]; View, cmd_arm_column, cmd_arm_column_describe;
            "armBeam" as "arm-beam" => arm_utility::ArmBeam, [WindowTransient, Presence]; View, cmd_arm_beam, cmd_arm_beam_describe;
            "armBeamArc" as "arm-beam-arc" => arm_utility::ArmBeamArc, [WindowTransient, Presence]; View, cmd_arm_beam_arc, cmd_arm_beam_arc_describe;
            "armColumnTilt" as "arm-column-tilt" => arm_utility::ArmColumnTilt, [WindowTransient, Presence]; View, cmd_arm_column_tilt, cmd_arm_column_tilt_describe;
            "armSupport" as "arm-support" => arm_utility::ArmSupport, [WindowTransient, Presence]; View, cmd_arm_support, cmd_arm_support_describe;
            "armLoadPoint" as "arm-load-point" => arm_utility::ArmLoadPoint, [WindowTransient, Presence]; View, cmd_arm_load_point, cmd_arm_load_point_describe;
            "armLoadLine" as "arm-load-line" => arm_utility::ArmLoadLine, [WindowTransient, Presence]; View, cmd_arm_load_line, cmd_arm_load_line_describe;
            "armLoadArea" as "arm-load-area" => arm_utility::ArmLoadArea, [WindowTransient, Presence]; View, cmd_arm_load_area, cmd_arm_load_area_describe;
            "armCurtainGrid" as "arm-curtain-grid" => arm_utility::ArmCurtainGrid, [WindowTransient, Presence]; View, cmd_arm_curtain_grid, cmd_arm_curtain_grid_describe;
            "armCurtainCell" as "arm-curtain-cell" => arm_utility::ArmCurtainCell, [WindowTransient, Presence]; View, cmd_arm_curtain_cell, cmd_arm_curtain_cell_describe;
            "armSlab" as "arm-slab" => arm_utility::ArmSlab, [WindowTransient, Presence]; View, cmd_arm_slab, cmd_arm_slab_describe;
            "armRoof" as "arm-roof" => arm_utility::ArmRoof, [WindowTransient, Presence]; View, cmd_arm_roof, cmd_arm_roof_describe;
            "armWindow" as "arm-window" => arm_utility::ArmWindow, [WindowTransient, Presence]; View, cmd_arm_window, cmd_arm_window_describe;
            "armDoor" as "arm-door" => arm_utility::ArmDoor, [WindowTransient, Presence]; View, cmd_arm_door, cmd_arm_door_describe;
            "armOpening" as "arm-opening" => arm_utility::ArmOpening, [WindowTransient, Presence]; View, cmd_arm_opening, cmd_arm_opening_describe;
            "armStair" as "arm-stair" => arm_utility::ArmStair, [WindowTransient, Presence]; View, cmd_arm_stair, cmd_arm_stair_describe;
            "armRailing" as "arm-railing" => arm_utility::ArmRailing, [WindowTransient, Presence]; View, cmd_arm_railing, cmd_arm_railing_describe;
            "armRamp" as "arm-ramp" => arm_utility::ArmRamp, [WindowTransient, Presence]; View, cmd_arm_ramp, cmd_arm_ramp_describe;
            "armComponent" as "arm-component" => arm_utility::ArmComponent, [WindowTransient, Presence]; View, cmd_arm_component, cmd_arm_component_describe;
            "armRoute" as "arm-route" => arm_utility::ArmRoute, [WindowTransient, Presence]; View, cmd_arm_route, cmd_arm_route_describe;
            "placeComponent" as "place-component" => browse_families::PlaceComponent, [HostOnly]; View, cmd_place_component, cmd_place_component_describe;
            "openFamily" as "open-family" => browse_families::OpenFamily, [HostOnly]; View, cmd_open_family, cmd_open_family_describe;
            "searchFamilies" as "search-families" => browse_families::SearchFamilies, [HostOnly]; View, cmd_search_families, cmd_search_families_describe;
            "setOverride" as "set-override" => set_override::SetOverride, [Artifact]; Mutation, cmd_set_override, cmd_set_override_describe;
            "gestureTurn" as "gesture-turn" => gesture_keys::GestureTurn, [Artifact, WindowTransient]; Mutation, cmd_gesture_turn, cmd_gesture_turn_describe;
            "gestureTurnBack" as "gesture-turn-back" => gesture_keys::GestureTurnBack, [Artifact, WindowTransient]; Mutation, cmd_gesture_turn_back, cmd_gesture_turn_back_describe;
            "gestureQuarter" as "gesture-quarter" => gesture_keys::GestureQuarter, [Artifact, WindowTransient]; Mutation, cmd_gesture_quarter, cmd_gesture_quarter_describe;
            "gestureMirror" as "gesture-mirror" => gesture_keys::GestureMirror, [Artifact, WindowTransient]; Mutation, cmd_gesture_mirror, cmd_gesture_mirror_describe;
            "gestureNext" as "gesture-next" => gesture_keys::GestureNext, [Artifact, WindowTransient, Presence]; Mutation, cmd_gesture_next, cmd_gesture_next_describe;
            "gesturePrevious" as "gesture-previous" => gesture_keys::GesturePrevious, [Artifact, WindowTransient, Presence]; Mutation, cmd_gesture_previous, cmd_gesture_previous_describe;
            "gestureRaise" as "gesture-raise" => gesture_keys::GestureRaise, [Artifact, WindowTransient]; Mutation, cmd_gesture_raise, cmd_gesture_raise_describe;
            "gestureLower" as "gesture-lower" => gesture_keys::GestureLower, [Artifact, WindowTransient]; Mutation, cmd_gesture_lower, cmd_gesture_lower_describe;
            "gestureBack" as "gesture-back" => gesture_keys::GestureBack, [Artifact, WindowTransient]; Mutation, cmd_gesture_back, cmd_gesture_back_describe;
            "gestureSystem" as "gesture-system" => gesture_keys::GestureSystem, [Artifact, WindowTransient]; Mutation, cmd_gesture_system, cmd_gesture_system_describe;
            "armSpace" as "arm-space" => arm_utility::ArmSpace, [WindowTransient, Presence]; View, cmd_arm_space, cmd_arm_space_describe;
            "armGrid" as "arm-grid" => arm_utility::ArmGrid, [WindowTransient, Presence]; View, cmd_arm_grid, cmd_arm_grid_describe;
            "armMeasure" as "arm-measure" => arm_utility::ArmMeasure, [WindowTransient, Presence]; View, cmd_arm_measure, cmd_arm_measure_describe;
            "armMove" as "arm-move" => arm_utility::ArmMove, [WindowTransient, Presence]; View, cmd_arm_move, cmd_arm_move_describe;
            "armRotate" as "arm-rotate" => arm_utility::ArmRotate, [WindowTransient, Presence]; View, cmd_arm_rotate, cmd_arm_rotate_describe;
            "armSlabWalls" as "arm-slab-walls" => arm_utility::ArmSlabWalls, [WindowTransient, Presence]; View, cmd_arm_slab_walls, cmd_arm_slab_walls_describe;
            "armCeiling" as "arm-ceiling" => arm_utility::ArmCeiling, [WindowTransient, Presence]; View, cmd_arm_ceiling, cmd_arm_ceiling_describe;
            "armCeilingSpace" as "arm-ceiling-space" => arm_utility::ArmCeilingSpace, [WindowTransient, Presence]; View, cmd_arm_ceiling_space, cmd_arm_ceiling_space_describe;
            "armSplitWall" as "arm-split-wall" => arm_utility::ArmSplitWall, [WindowTransient, Presence]; View, cmd_arm_split_wall, cmd_arm_split_wall_describe;
            "armCopy" as "arm-copy" => arm_utility::ArmCopy, [WindowTransient, Presence]; View, cmd_arm_copy, cmd_arm_copy_describe;
            "armMirror" as "arm-mirror" => arm_utility::ArmMirror, [WindowTransient, Presence]; View, cmd_arm_mirror, cmd_arm_mirror_describe;
            "armArray" as "arm-array" => arm_utility::ArmArray, [WindowTransient, Presence]; View, cmd_arm_array, cmd_arm_array_describe;
            "armArrayRadial" as "arm-array-radial" => arm_utility::ArmArrayRadial, [WindowTransient, Presence]; View, cmd_arm_array_radial, cmd_arm_array_radial_describe;
            "armOffset" as "arm-offset" => arm_utility::ArmOffset, [WindowTransient, Presence]; View, cmd_arm_offset, cmd_arm_offset_describe;
            "armTrim" as "arm-trim" => arm_utility::ArmTrim, [WindowTransient, Presence]; View, cmd_arm_trim, cmd_arm_trim_describe;
            "armExtend" as "arm-extend" => arm_utility::ArmExtend, [WindowTransient, Presence]; View, cmd_arm_extend, cmd_arm_extend_describe;
            "armAlign" as "arm-align" => arm_utility::ArmAlign, [WindowTransient, Presence]; View, cmd_arm_align, cmd_arm_align_describe;
            "armSplit" as "arm-split" => arm_utility::ArmSplit, [WindowTransient, Presence]; View, cmd_arm_split, cmd_arm_split_describe;
            "armDimension" as "arm-dimension" => arm_utility::ArmDimension, [WindowTransient, Presence]; View, cmd_arm_dimension, cmd_arm_dimension_describe;
            "armTag" as "arm-tag" => arm_utility::ArmTag, [WindowTransient, Presence]; View, cmd_arm_tag, cmd_arm_tag_describe;
            "armTextNote" as "arm-text-note" => arm_utility::ArmTextNote, [WindowTransient, Presence]; View, cmd_arm_text_note, cmd_arm_text_note_describe;
            "armLeader" as "arm-leader" => arm_utility::ArmLeader, [WindowTransient, Presence]; View, cmd_arm_leader, cmd_arm_leader_describe;
            "armSweep" as "arm-sweep" => arm_utility::ArmSweep, [WindowTransient, Presence]; View, cmd_arm_sweep, cmd_arm_sweep_describe;
            "flipWalls" as "flip-walls" => flip_walls::FlipWalls, [Artifact]; Mutation, cmd_flip_walls, cmd_flip_walls_describe;
            "armCorner" as "arm-corner" => arm_utility::ArmCorner, [WindowTransient, Presence]; View, cmd_arm_corner, cmd_arm_corner_describe;
            "armFillet" as "arm-fillet" => arm_utility::ArmFillet, [WindowTransient, Presence]; View, cmd_arm_fillet, cmd_arm_fillet_describe;
            "armMatch" as "arm-match" => arm_utility::ArmMatch, [WindowTransient, Presence]; View, cmd_arm_match, cmd_arm_match_describe;
            "armPaste" as "arm-paste" => arm_utility::ArmPaste, [WindowTransient, Presence]; View, cmd_arm_paste, cmd_arm_paste_describe;
            "pasteInPlace" as "paste-in-place" => clipboard_actions::PasteInPlace, [Artifact]; Mutation, cmd_paste_in_place, cmd_paste_in_place_describe;
            "duplicateSelection" as "duplicate-selection" => clipboard_actions::DuplicateSelection, [Artifact]; Mutation, cmd_duplicate_selection, cmd_duplicate_selection_describe;
            "selectPlaced" as "select-placed" => clipboard_actions::SelectPlaced, [HostOnly]; View, cmd_select_placed, cmd_select_placed_describe;
            "selectSimilar" as "select-similar" => clipboard_actions::SelectSimilar, [HostOnly]; View, cmd_select_similar, cmd_select_similar_describe;
            "copyToStoreys" as "copy-to-storeys" => clipboard_actions::CopyToStoreys, [Artifact]; Mutation, cmd_copy_to_storeys, cmd_copy_to_storeys_describe;
            "tagUntagged" as "tag-untagged" => tag_untagged::TagUntagged, [Artifact]; Mutation, cmd_tag_untagged, cmd_tag_untagged_describe;
            "groupSelection" as "group-selection" => groups::GroupSelection, [Artifact]; Mutation, cmd_group_selection, cmd_group_selection_describe;
            "ungroupSelection" as "ungroup-selection" => groups::UngroupSelection, [Artifact]; Mutation, cmd_ungroup_selection, cmd_ungroup_selection_describe;
            "removeFromGroup" as "remove-from-group" => groups::RemoveFromGroup, [Artifact]; Mutation, cmd_remove_from_group, cmd_remove_from_group_describe;
            "enterGroup" as "enter-group" => groups::EnterGroup, [Config, WindowTransient]; View, cmd_enter_group, cmd_enter_group_describe;
            "leaveGroup" as "leave-group" => groups::LeaveGroup, [Config, WindowTransient]; View, cmd_leave_group, cmd_leave_group_describe;
            "flipOpenings" as "flip-openings" => flip_openings::FlipOpenings, [Artifact]; Mutation, cmd_flip_openings, cmd_flip_openings_describe;
            "isolateElements" as "isolate-elements" => view_actions::IsolateElements, [Config, WindowConfig]; View, cmd_isolate_elements, cmd_isolate_elements_describe;
            "hideElements" as "hide-elements" => view_actions::HideElements, [Config, WindowConfig]; View, cmd_hide_elements, cmd_hide_elements_describe;
            "showAllElements" as "show-all-elements" => view_actions::ShowAllElements, [Config, WindowConfig]; View, cmd_show_all_elements, cmd_show_all_elements_describe;
            "viewStoreyUp" as "view-storey-up" => view_actions::ViewStoreyUp, [WindowConfig, Presence]; View, cmd_view_storey_up, cmd_view_storey_up_describe;
            "viewStoreyDown" as "view-storey-down" => view_actions::ViewStoreyDown, [WindowConfig, Presence]; View, cmd_view_storey_down, cmd_view_storey_down_describe;
            "joinWalls" as "join-walls" => wall_joins::JoinWalls, [Artifact]; Mutation, cmd_join_walls, cmd_join_walls_describe;
            "unjoinWalls" as "unjoin-walls" => wall_joins::UnjoinWalls, [Artifact]; Mutation, cmd_unjoin_walls, cmd_unjoin_walls_describe;
            "attachWallBases" as "attach-wall-bases" => wall_joins::AttachWallBases, [Artifact]; Mutation, cmd_attach_wall_bases, cmd_attach_wall_bases_describe;
            "detachWalls" as "detach-walls" => wall_joins::DetachWalls, [Artifact]; Mutation, cmd_detach_walls, cmd_detach_walls_describe;
            "attachWalls" as "attach-walls" => attach_walls::AttachWalls, [Artifact]; Mutation, cmd_attach_walls, cmd_attach_walls_describe;
            "storeyUp" as "storey-up" => move_storey::StoreyUp, [Artifact]; Mutation, cmd_storey_up, cmd_storey_up_describe;
            "storeyDown" as "storey-down" => move_storey::StoreyDown, [Artifact]; Mutation, cmd_storey_down, cmd_storey_down_describe;
            "splitWall" as "split-wall-at" => split_wall::SplitWallAt, [Artifact]; Mutation, cmd_split_wall, cmd_split_wall_describe;
            "setProperty" as "set-property" => set_property::SetProperty, [Artifact]; Mutation, cmd_set_property, cmd_set_property_describe;
            "removeProperty" as "remove-property" => remove_property::RemoveProperty, [Artifact]; Mutation, cmd_remove_property, cmd_remove_property_describe;
            "importIssues" as "import-issues" => import_issues::ImportIssues, [HostOnly]; View, cmd_import_issues, cmd_import_issues_describe;
            "importModel" as "import-model" => import_model::ImportModel, [HostOnly]; View, cmd_import_model, cmd_import_model_describe;
            "setClassification" as "set-classification" => set_classification::SetClassification, [Artifact]; Mutation, cmd_set_classification, cmd_set_classification_describe;
            "removeClassification" as "remove-classification" => remove_classification::RemoveClassification, [Artifact]; Mutation, cmd_remove_classification, cmd_remove_classification_describe;
            "applyTemplate" as "apply-template" => apply_template::ApplyTemplate, [Artifact]; Mutation, cmd_apply_template, cmd_apply_template_describe;
            "editTemplate" as "edit-template" => edit_template::EditTemplate, [Artifact]; Mutation, cmd_edit_template, cmd_edit_template_describe;
            "editClassification" as "edit-classification" => edit_classification::EditClassification, [Artifact]; Mutation, cmd_edit_classification, cmd_edit_classification_describe;
            "searchClassification" as "search-classification" => search_classification::SearchClassification, [HostOnly]; View, cmd_search_classification, cmd_search_classification_describe;
            "placeElements" as "place-at" => place_elements::PlaceAt, [Artifact]; Mutation, cmd_place_elements, cmd_place_elements_describe;
            "placeGridColumns" as "place-grid-columns" => place_grid_columns::PlaceGridColumns, [Artifact]; Mutation, cmd_place_grid_columns, cmd_place_grid_columns_describe;
            "selectFindings" as "select-findings" => select_findings::SelectFindings, [HostOnly]; View, cmd_select_findings, cmd_select_findings_describe;
            "viewClash" as "view-clash" => coordinate::ViewClash, [WindowConfig]; View, cmd_view_clash, cmd_view_clash_describe;
            "raiseIssue" as "raise-issue" => coordinate::RaiseIssue, [Artifact]; Mutation, cmd_raise_issue, cmd_raise_issue_describe;
            "captureViewpoint" as "capture-viewpoint" => coordinate::CaptureViewpoint, [Artifact]; Mutation, cmd_capture_viewpoint, cmd_capture_viewpoint_describe;
            "restoreViewpoint" as "restore-viewpoint" => coordinate::RestoreViewpoint, [WindowConfig]; View, cmd_restore_viewpoint, cmd_restore_viewpoint_describe;
            "cursorLeft" as "cursor-left" => cursor_keys::CursorLeft, [Artifact, WindowTransient]; Mutation, cmd_cursor_left, cmd_cursor_left_describe;
            "cursorRight" as "cursor-right" => cursor_keys::CursorRight, [Artifact, WindowTransient]; Mutation, cmd_cursor_right, cmd_cursor_right_describe;
            "cursorUp" as "cursor-up" => cursor_keys::CursorUp, [Artifact, WindowTransient]; Mutation, cmd_cursor_up, cmd_cursor_up_describe;
            "cursorDown" as "cursor-down" => cursor_keys::CursorDown, [Artifact, WindowTransient]; Mutation, cmd_cursor_down, cmd_cursor_down_describe;
            "cursorLeftFar" as "cursor-left-far" => cursor_keys::CursorLeftFar, [Artifact, WindowTransient]; Mutation, cmd_cursor_left_far, cmd_cursor_left_far_describe;
            "cursorRightFar" as "cursor-right-far" => cursor_keys::CursorRightFar, [Artifact, WindowTransient]; Mutation, cmd_cursor_right_far, cmd_cursor_right_far_describe;
            "cursorUpFar" as "cursor-up-far" => cursor_keys::CursorUpFar, [Artifact, WindowTransient]; Mutation, cmd_cursor_up_far, cmd_cursor_up_far_describe;
            "cursorDownFar" as "cursor-down-far" => cursor_keys::CursorDownFar, [Artifact, WindowTransient]; Mutation, cmd_cursor_down_far, cmd_cursor_down_far_describe;
            "cursorPlace" as "cursor-place" => cursor_keys::CursorPlace, [Config, Artifact, WindowTransient]; Mutation, cmd_cursor_place, cmd_cursor_place_describe;
            "bimOutlinePage" as "bim-outline-page" => bim_outline_page::BimOutlinePage, [WindowTransient]; View, cmd_bim_outline_page, cmd_bim_outline_page_describe;
            "engagementInput" as "engagement-input" => engagement_input::EngagementInput, [WindowTransient, Presence]; View, cmd_engagement_input, cmd_engagement_input_describe;
            "engagementSubmit" as "engagement-submit" => engagement_submit::EngagementSubmit, [Config, Artifact, WindowTransient, Presence]; Mutation, cmd_engagement_submit, cmd_engagement_submit_describe;
            "applyConditions" as "apply-conditions" => conditions::ApplyConditions, [Artifact]; Mutation, cmd_apply_conditions, cmd_apply_conditions_describe;
            "clearConditions" as "clear-conditions" => conditions::ClearConditions, [Artifact]; Mutation, cmd_clear_conditions, cmd_clear_conditions_describe;
        }
    };
}

macro_rules! command_enum {
    ($($id:literal as $key:literal => $module:ident :: $payload:ident, [$($lane:ident),+]; $kind:ident, $label:ident, $describe:ident;)+) => {
        semio_plugin::app_commands! {
            /// 🎯️ `BimModelApp::Command`: the sole dispatch surface of the editor, generated from the command table.
            pub enum BimCommand for ModelSnapshot, ModelMutation, BimConfig, BimConfigMutation, ctx = BimDispatchCtx<'_> {
                $($id as $key => $module::$payload),+
            }
        }
    };
}

macro_rules! tool_roster {
    ($($id:literal as $key:literal => $module:ident :: $payload:ident, [$($lane:ident),+]; $kind:ident, $label:ident, $describe:ident;)+) => {
        /// 🧵️ Every bounded first-step tool of the editor, in command-table order.
        pub const BIM_TOOL_IDS: &[&str] = &[$($id),+];
        pub const BIM_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[$(ArtifactToolPublicationContract { tool_id: $id, lanes: &[$(ArtifactToolPublicationLane::$lane),+] }),+];
    };
}

macro_rules! manifest_actions {
    ($($id:literal as $key:literal => $module:ident :: $payload:ident, [$($lane:ident),+]; $kind:ident, $label:ident, $describe:ident;)+) => {
        /// 📇️ The manifest action of every command row.
        pub(crate) fn command_actions() -> Vec<ActionDefinition> {
            vec![$(ActionDefinition::new($id, BimLabels::localized(|labels| labels.$label), ActionKind::$kind, "box").describe(BimLabels::localized(|labels| labels.$describe))),+]
        }
    };
}

bim_command_table!(command_enum);
bim_command_table!(tool_roster);

/// 👪️ What a command or the clipboard acts on, which is what the window highlights: the selection read through its groups, without what the window does not show when the model changes.
pub fn resolve_selection(ctx: &mut BimDispatchCtx, snapshot: &ModelSnapshot, entered: &str, edits: bool) {
    ctx.selected = semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::grouped(snapshot, &ctx.selected, entered);
    if edits {
        semio_s_artifact_bim_model_gestures::editor::bim::gestures::conceal_hidden_selection(ctx, snapshot);
    }
}

/// 🙈️ Whether a command that reaches no window with its own hidden elements would remove a grouped element some window hides, answering that window.
pub fn hidden_elsewhere(snapshot: &ModelSnapshot, config: &BimConfig, window_kind: &str, selected: &[String]) -> Option<String> {
    if [plan::WINDOW_KIND_ID, world::WINDOW_KIND_ID, section::WINDOW_KIND_ID].contains(&window_kind) {
        return None;
    }
    let grouped: Vec<&String> = selected.iter().filter(|id| snapshot.groups.values().any(|group| group.members.contains(id))).collect();
    config.concealing.iter().find(|window| {
        let shown = semio_s_artifact_bim_model_kit::editor::bim::kit::Shown::of(snapshot, &window.hidden, &window.isolated);
        grouped.iter().any(|id| !shown.element(id))
    }).map(|window| window.window.clone())
}

/// 🚫️ The refusal of a removal [`hidden_elsewhere`] stops.
pub fn hidden_elsewhere_refusal(window: String) -> Fault {
    semio_s_artifact_bim_model_kit::editor::bim::kit::fault("bim.selection.hidden-elsewhere", "a group in the selection has elements hidden in a view").with_param("window", window)
}

/// 👁️ Runs a command on what its window shows: a command that edits the model never sees a selected element the window does not show, refuses when only such elements were there to act on and says how many it left out otherwise.
pub fn dispatch_on_shown(command: &BimCommand, doc: &ArtifactView<'_, ModelSnapshot>, cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let id = command.command_id();
    let edits = BIM_PUBLICATION_CONTRACTS.iter().any(|contract| contract.tool_id == id && contract.lanes.iter().any(|lane| matches!(lane, ArtifactToolPublicationLane::Artifact)));
    ctx.window_transient.entered_group.clone_from(&cfg.snapshot.entered_group);
    if id != "removeFromGroup" {
        resolve_selection(ctx, doc.snapshot, &cfg.snapshot.entered_group, edits);
    } else {
        semio_s_artifact_bim_model_gestures::editor::bim::gestures::conceal_hidden_selection(ctx, doc.snapshot);
    }
    let open: Vec<&str> = ctx.view.map(|view| view.window_instances.iter().map(|window| window.id.as_str()).collect()).unwrap_or_default();
    if let Some(window) = hidden_elsewhere(doc.snapshot, &cfg.snapshot.forgetting_closed(&open), &ctx.window_kind, &ctx.selected).filter(|_| id == "deleteSelection") {
        return Err(hidden_elsewhere_refusal(window));
    }
    let pointed = ["canvas", "world", "gesture", "cursor", "engagement"].iter().any(|prefix| id.starts_with(prefix));
    let only_hidden = !ctx.concealed.is_empty() && ctx.selected.is_empty() && !pointed;
    let outcome = match command.dispatch(doc, cfg, ctx) {
        Ok(emit) if !only_hidden || !emit.artifact_mutations.is_empty() => Ok(emit),
        Err(fault) if !only_hidden => Err(fault),
        _ => Err(semio_s_artifact_bim_model_kit::editor::bim::kit::fault("bim.selection.hidden", "nothing selected is shown in this window")),
    };
    let mut emit = outcome?;
    let edited = !emit.artifact_mutations.is_empty() || emit.artifact_mutation_pages.is_some();
    if let Some(labels) = ctx.labels().filter(|_| edited && !pointed && !ctx.concealed.is_empty()) {
        emit.effects.push(semio_plugin::Effect::Notify { message: labels.selection_skipped.as_str().replace("{count}", &ctx.concealed.len().to_string()) });
    }
    let mut config = cfg.snapshot.clone();
    if let Some(transient) = &ctx.transient_out {
        config.entered_group.clone_from(&transient.entered_group);
    }
    if let Some((window, hidden, isolated)) = ctx.visibility_out.take() {
        config = config.concealing_now(&window, hidden, isolated).forgetting_closed(&open);
    }
    if config != *cfg.snapshot {
        emit.config_mutations.push(BimConfigMutation::Replace(semio_s_artifact_bim_model_tests::editor::bim::config::Replace { config }));
    }
    Ok(emit)
}
bim_command_table!(manifest_actions);
//#endregion 🔖️CommandTable

//#region 🔖️ActionBridge

/// 🌉️ Host-action bridge into the closed `BimCommand` enum: the shells speak `{action, args}` with camelCase keys, every payload derives `FromValue` over snake_case, so this boundary
/// folds the keys, applies the per-verb aliases and decodes.
#[path = "🔀️args-bridge/🦀️.rs"]
pub mod args_bridge;

//#endregion 🔖️ActionBridge

#[path = "🗃️io-and-retained-commands/🦀️.rs"]
mod io_and_retained_commands;
pub use io_and_retained_commands::*;

pub use semio_s_artifact_bim_model_shell::editor::bim::fault_notices::*;

#[path = "🖥️play-app/🦀️.rs"]
mod play_app;
pub use play_app::*;

#[path = "📋️manifest/🦀️.rs"]
mod manifest;
pub use manifest::*;



#[cfg(any(test, feature = "testkit"))]
#[path = "🧪️tests/🧰️fixture/🦀️.rs"]
pub mod fixture;



//#region 🧩️Modules




//#endregion 🧩️Modules
