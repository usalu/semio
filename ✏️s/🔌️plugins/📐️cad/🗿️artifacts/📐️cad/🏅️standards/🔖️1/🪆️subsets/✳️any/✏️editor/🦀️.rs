//! 📐️ CAD play app — the plugin's play app: its `ArtifactApp` impl (dispatch-only), the
//! `CadPlayRuntime` scratch mirror of `CadConfig`, the shared view/export helpers its command,
//! panel and window nodes build on, and the manifest that stitches those nodes together.
//!
//! 🧭️ Every behavioural arm lives in `🎮️commands/<group>/🦀️.rs`; every rendered surface in
//! `📌️panels/<panel>` or `🎭️modes/✏️edit/🪟️windows/<window>`. This file dispatches and stitches.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_cad_cad_commands::{camera::set_camera, camera::set_projection, camera::set_projection_param};
use semio_s_artifact_cad_cad_commands::contribution::set_contributions;
use semio_s_artifact_cad_cad_commands::{engagement::engagement_abort, engagement::engagement_input, engagement::engagement_possible_select, engagement::engagement_repeat_last, engagement::engagement_submit, engagement::start_tool, engagement::world_pointer_down, engagement::world_pointer_move, engagement::world_pointer_up, engagement::world_tool_pick};
use semio_s_artifact_cad_cad_commands::{io::import_cad_file, io::load_raw_request, io::save_current, io::save_in_play, io::save_selected};
use semio_s_artifact_cad_cad_commands::model_definition::set_active_example;
use semio_s_artifact_cad_cad_commands::preview_result;
use semio_s_artifact_cad_cad_commands::{node::add_node, node::rename_node, node::set_node_selection};
use semio_s_artifact_cad_cad_commands::{annotation::drag_annotation, annotation::delete_annotation, annotation::delete_construction_plane, annotation::patch_annotation, annotation::rename_construction_plane, annotation::set_construction_plane};
use semio_s_artifact_cad_cad_commands::{layer::add_layer, layer::delete_layer, layer::move_layer, layer::rename_layer, layer::set_layer_color, layer::set_layer_hidden, layer::set_layer_locked, layer::set_layer_material};
use semio_s_artifact_cad_cad_commands::{object::add_object, object::delete_object, object::duplicate_object, object::group_selection, object::ungroup_selection, object::patch_object, object::patch_selection};
use semio_s_artifact_cad_cad_commands::{reference::patch_cad_play_reference, reference::reference_hover, reference::set_reference_hidden, reference::set_reference_locked, reference::set_reference_selection};
use semio_s_artifact_cad_cad_commands::{sun::set_sun_azimuth, sun::set_sun_elevation, sun::set_sun_intensity, sun::toggle_sun};
use semio_s_artifact_cad_cad_commands::{transform::apply_transformation, transform::rotate_selection, transform::scale_selection, transform::translate_selection};
use semio_s_artifact_cad_cad_commands::utility::set_dislocate_option;
use semio_s_artifact_cad_cad_commands::view::{end_isolation, isolate_selection, set_display_mode, set_grid_step, set_pick_filter, set_section_plane, set_snap, set_standard_view, zoom_extents, zoom_selection};
use semio_s_artifact_cad_cad_commands::visibility::{hide_others, hide_selection, lock_selection, show_all, unlock_all, unlock_selection};
use semio_s_artifact_cad_cad_config::{cad_sun_config_to_world, CadConfig, CadConfigMutation, CadDislocateOptions, SetContributionsEdit};
use semio_s_artifact_cad_cad_interaction::{self, apply_event, can_commit, keyed_transitions, resolve_interaction_key, start_session, CadEngagementScratch};
use semio_s_artifact_cad_cad_modes as edit;
use semio_s_artifact_cad_cad_modes::with_group_rows;
use semio_s_artifact_cad_cad_modes::annotations::with_plane_options;
use semio_s_artifact_cad_cad_transform::{cad_import_objects_emit, CadPaneModels, CadToolEntry, CadToolLeaf, CadTransformRecord};
use semio_s_artifact_cad_cad_modes::window_transient;
use semio_s_artifact_cad_cad_transient::CadWorldWindowTransient;
use semio_s_artifact_cad_cad_modes::{windows::building, windows::config::cad_pane_of_window, windows::config::runtime_of, windows::energy, windows::shape, windows::structure_classic};
use semio_s_artifact_cad_cad_panels::{catalogue, document, inspection};
use semio_s_artifact_cad_cad_kit::{cad_active_plane, cad_attach_scene_on, editor::cad::terminology::cad_labels, make_object_for_typology, result_slot, CadDispatchCtx, CadInteractionSnapshot, CadPlayRuntime, CadPlayView};
use semio_s_artifact_cad_cad_mutations::CadMutation;
use semio_s_artifact_cad_cad_model::{geometry::cad_object_from_model_element, geometry::model_element_from_cad_object, geometry::objects_from_model_snapshot, geometry::CadObject, geometry::CAD_OBJECT_PSET};
use semio_s_artifact_cad_cad_io::CadSolidExport;
use semio_s_artifact_cad_cad_inferences::{accepted_cad_computer_stat_ids, cad_camera_projection_config, ensure_object_solid_handle, forest_play_scene, next_cad_id, CAD_EXAMPLE_FOREST_LEFT, CAD_MODEL_DEFINITION_BUILDING, CAD_MODEL_DEFINITION_ENERGY, CAD_MODEL_DEFINITION_SHAPE, CAD_MODEL_DEFINITION_STRUCTURE_CLASSIC};
use semio_s_artifact_cad_cad_model::{snapshot::artifact_kind, snapshot::CadCamera, snapshot::CadPaneId, snapshot::CadSnapshot, snapshot::CadWorkingScene, snapshot::CAD_DOCUMENT_SCHEMA};
use semio_s_artifact_cad_cad_play::CadComposedPanes;
use {semio_s_artifact_stdio_semio_model::schema::mutations::remove_element::RemoveElement, semio_s_artifact_stdio_semio_model::schema::mutations::set_element::SetElement, semio_s_artifact_stdio_semio_model::schema::mutations::SemioModelMutation};
#[cfg(test)] use semio_s_artifact_stdio_semio_model::schema::mutations::insert_element::InsertElement;
use semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelElement;
use semio_framework::kernel::Effect;
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory, ToolJobFactoryError};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::tree_item as framework_tree_item;
use semio_plugin::tree_item_with_action;
use semio_plugin::world3d_camera_projection_json;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionDefinition;
use semio_plugin::ActionDescriptor;
use semio_plugin::ActionKind;
use semio_plugin::AppActionRegistry;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ChildContentView;

#[path = "📤️native-brep-pack/🦀️.rs"]
mod native_brep_pack;
use semio_plugin::CommandDefinition;
use semio_plugin::ConfigView;
use semio_plugin::ContextMenuItemSpec;
use semio_plugin::ContextMenuRequest;
use semio_plugin::DraftView;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Media;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_plugin::Menu;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiText;
use semio_plugin::UiValue;
use semio_plugin::UtilityCategory;
use semio_plugin::UtilityDefinition;
use semio_plugin::ViewModel;
use semio_plugin::WindowEngagement;
use semio_plugin::WindowMeasure;
use semio_plugin::WorldSunConfig;
use semio_framework_3d_brep_engine::{Brep, GeometryHandle};
// 🚧️ SDK GAP: `ArtifactEditor`/`Editor`/`Dialect` (ticket 26/08/16 contract §2.1/§2.4)? are not yet
// in `semio_plugin`'s curated crate-root re-export list (`🔌️plugin/🦀️.rs:17858`)
// — only reachable through the `app` submodule they're actually declared in. Not fixable here
// (`🧰️framework/**` is outside this packet's lease); flagged for W1-A in the migration report.
use semio_plugin::app::{ArtifactEditor, Dialect, Editor};
use semio_framework_value_derive::{FromValue, ToValue};
// 🌉️ Test harness only — `protocol::json` (the `pack::json` re-export) carries its own first-party
// `json!` macro (`Value`-producing, same object/array literal syntax as `serde_json::json!`) and
// `Value` type (`Index`/`PartialEq<&str>`/`as_*` parity with `serde_json::Value`), so no
// `serde_json` dependency survives even here (ticket 26/09/01/
// RUNTIME-DEPENDENCY-ELIMINATION-FOR-S-PLUGINS-AND-ARTIFACTS).
#[cfg(test)]
use semio_framework_pack_json::Value;
use std::collections::HashMap;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Commands

semio_plugin::app_commands! {
    /// 🎯️ `CadPlayApp::Command` — the SOLE dispatch surface for cad's own behavior, decomposed into
    /// one `🎮️commands/<group>/<command>` payload module per row. Row order IS the binary variant
    /// ordinal and the two literals are two different vocabularies (camelCase manifest action id,
    /// kebab wire keyword) — both are copied verbatim from the pre-consolidation `CadCommand` enum.
    pub enum CadCommand for CadSnapshot, CadMutation, CadConfig, CadConfigMutation, ctx = CadDispatchCtx {
        "addObject" as "add-object" => add_object::AddObject,
        "patchObject" as "patch-object" => patch_object::PatchObject,
        "patchSelection" as "patch-selection" => patch_selection::PatchSelection,
        "deleteObject" as "delete-object" => delete_object::DeleteObject,
        "duplicateObject" as "duplicate-object" => duplicate_object::DuplicateObject,
        "groupSelection" as "group-selection" => group_selection::GroupSelection,
        "ungroupSelection" as "ungroup-selection" => ungroup_selection::UngroupSelection,
        "addNode" as "add-node" => add_node::AddNode,
        "renameNode" as "rename-node" => rename_node::RenameNode,
        "addLayer" as "add-layer" => add_layer::AddLayer,
        "renameLayer" as "rename-layer" => rename_layer::RenameLayer,
        "setLayerColor" as "set-layer-color" => set_layer_color::SetLayerColor,
        "setLayerMaterial" as "set-layer-material" => set_layer_material::SetLayerMaterial,
        "setLayerHidden" as "set-layer-hidden" => set_layer_hidden::SetLayerHidden,
        "setLayerLocked" as "set-layer-locked" => set_layer_locked::SetLayerLocked,
        "moveLayer" as "move-layer" => move_layer::MoveLayer,
        "deleteLayer" as "delete-layer" => delete_layer::DeleteLayer,
        "translateSelection" as "translate-selection" => translate_selection::TranslateSelection,
        "rotateSelection" as "rotate-selection" => rotate_selection::RotateSelection,
        "scaleSelection" as "scale-selection" => scale_selection::ScaleSelection,
        "applyTransformation" as "apply-transformation" => apply_transformation::ApplyTransformation,
        "importCadFile" as "import-cad-file" => import_cad_file::ImportCadFile,
        "patchCadPlayReference" as "patch-cad-play-reference" => patch_cad_play_reference::PatchCadPlayReference,
        "setReferenceHidden" as "set-reference-hidden" => set_reference_hidden::SetReferenceHidden,
        "setReferenceLocked" as "set-reference-locked" => set_reference_locked::SetReferenceLocked,
        "engagementSubmit" as "engagement-submit" => engagement_submit::EngagementSubmit,
        "setActiveExample" as "set-active-example" => set_active_example::SetActiveExample,
        "worldPointerDown" as "world-pointer-down" => world_pointer_down::WorldPointerDown,
        "worldPointerUp" as "world-pointer-up" => world_pointer_up::WorldPointerUp,

        "setCamera" as "camera" => set_camera::SetCamera,
        "setProjection" as "projection" => set_projection::SetProjection,
        "setProjectionParam" as "projection-param" => set_projection_param::SetProjectionParam,
        "setDislocateOption" as "dislocate-option" => set_dislocate_option::SetDislocateOption,
        "setNodeSelection" as "set-node-selection" => set_node_selection::SetNodeSelection,
        "setReferenceSelection" as "reference-selection" => set_reference_selection::SetReferenceSelection,
        "referenceHover" as "reference-hover" => reference_hover::ReferenceHover,
        "engagementInput" as "engagement-input" => engagement_input::EngagementInput,
        "engagementPossibleSelect" as "engagement-possible-select" => engagement_possible_select::EngagementPossibleSelect,
        "engagementRepeatLast" as "engagement-repeat-last" => engagement_repeat_last::EngagementRepeatLast,
        "engagementAbort" as "engagement-abort" => engagement_abort::EngagementAbort,
        "worldPointerMove" as "world-pointer-move" => world_pointer_move::WorldPointerMove,
        "previewResult" as "preview-result" => preview_result::PreviewResult,
        "toggleSun" as "toggle-sun" => toggle_sun::ToggleSun,
        "setSunAzimuth" as "sun-azimuth" => set_sun_azimuth::SetSunAzimuth,
        "setSunElevation" as "sun-elevation" => set_sun_elevation::SetSunElevation,
        "setSunIntensity" as "sun-intensity" => set_sun_intensity::SetSunIntensity,
        "setContributions" as "contributions" => set_contributions::SetContributions,

        "saveSelected" as "save-selected" => save_selected::SaveSelected,
        "saveInPlay" as "save-in-play" => save_in_play::SaveInPlay,
        "saveCurrent" as "save-current" => save_current::SaveCurrent,
        "loadRawRequest" as "load-raw-request" => load_raw_request::LoadRawRequest,
        "worldToolPick" as "world-tool-pick" => world_tool_pick::WorldToolPick,
        "startTool" as "start-tool" => start_tool::StartTool,
        "dragAnnotation" as "drag-annotation" => drag_annotation::DragAnnotation,
        "patchAnnotation" as "patch-annotation" => patch_annotation::PatchAnnotation,
        "deleteAnnotation" as "delete-annotation" => delete_annotation::DeleteAnnotation,
        "setConstructionPlane" as "set-construction-plane" => set_construction_plane::SetConstructionPlane,
        "renameConstructionPlane" as "rename-construction-plane" => rename_construction_plane::RenameConstructionPlane,
        "deleteConstructionPlane" as "delete-construction-plane" => delete_construction_plane::DeleteConstructionPlane,
        "setStandardView" as "standard-view" => set_standard_view::SetStandardView,
        "zoomExtents" as "zoom-extents" => zoom_extents::ZoomExtents,
        "zoomSelection" as "zoom-selection" => zoom_selection::ZoomSelection,
        "setDisplayMode" as "display-mode" => set_display_mode::SetDisplayMode,
        "setPickFilter" as "pick-filter" => set_pick_filter::SetPickFilter,
        "setSectionPlane" as "section-plane" => set_section_plane::SetSectionPlane,
        "setSnap" as "snap-kind" => set_snap::SetSnap,
        "setGridStep" as "grid-step" => set_grid_step::SetGridStep,
        "isolateSelection" as "isolate-selection" => isolate_selection::IsolateSelection,
        "endIsolation" as "end-isolation" => end_isolation::EndIsolation,
        "hideSelection" as "hide-selection" => hide_selection::HideSelection,
        "hideOthers" as "hide-others" => hide_others::HideOthers,
        "showAll" as "show-all" => show_all::ShowAll,
        "lockSelection" as "lock-selection" => lock_selection::LockSelection,
        "unlockSelection" as "unlock-selection" => unlock_selection::UnlockSelection,
        "unlockAll" as "unlock-all" => unlock_all::UnlockAll,
    }
}

#[path = "⌨️command-from-action/🦀️.rs"]
mod command_from_action;
use command_from_action::*;

#[path = "🧵️retained-command-tools/🦀️.rs"]
mod retained_command_tools;
use retained_command_tools::*;

#[path = "📤️media-export-job/🦀️.rs"]
mod media_export_job;
use media_export_job::*;

#[path = "📂️picked-import-job/🦀️.rs"]
mod picked_import_job;
#[path = "📋️clipboard-job/🦀️.rs"]
mod clipboard_job;
use picked_import_job::CadPickedImportWork;
use clipboard_job::CadClipboardWork;

#[path = "⏳️operation-progress/🦀️.rs"]
pub mod operation_progress;
use operation_progress::with_operation_progress;

use semio_s_artifact_cad_cad_kit::{artifact_store_preparation::CadArtifactStorePreparationFactory, config_store_preparation::CadConfigStorePreparationFactory, fault_notices::cad_fault_notices};
pub use semio_s_artifact_cad_cad_kit::fault_notices::{cad_unlink_fault, cad_unlink_faults};

#[path = "🪟️editor-and-interaction-scope/🦀️.rs"]
mod editor_and_interaction_scope;

pub use semio_s_artifact_cad_cad_manifest::*;

//#endregion 🔖️Commands

//#region 🔖️PlayApp
// 📐️ B1/WORKFLOWS-END-TO-END-TYPED-PORTS: unit-struct-shaped pure `ArtifactApp` — every former
// `CadPlayRuntime`/`self.runtime` field lives in `CadConfig` (written through `CadConfigMutation`s with real
// `backwards`) or, for the per-frame engagement state, in the addressed world window's transient (design §17.4).
#[derive(Default, Clone, Copy)]
pub struct CadPlayApp;

/// 🔮️ Gives the running tool the live result its window computed of the document as it is now, for the view and the window
/// chrome to show.
fn attach_result(runtime: &mut CadPlayRuntime, doc: &ArtifactView<'_, CadSnapshot>, view_state: &ViewModel) {
    let plane = cad_active_plane(runtime, doc.snapshot);
    if let (Some(session), Some(window)) = (runtime.engagement_session.as_mut(), view_state.window_id.as_deref()) {
        cad_attach_scene_on(session, doc.snapshot, &doc.children, plane);
        semio_s_artifact_cad_cad_interaction::result::attach(session, &result_slot(doc.snapshot, window));
    }
}

impl CadPlayApp {
    /// 🪟️ The one window-chrome implementation both trait entry points share — `interaction` is the
    /// live `"cad"` domain for the request-context twin and empty for the interaction-less one.
    fn window_engagements_body(doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, view_state: &ViewModel, transient: &CadWorldWindowTransient, selected: &[String]) -> HashMap<String, WindowEngagement> {
        let mut runtime = runtime_of(cfg, transient);
        attach_result(&mut runtime, doc, view_state);
        let labels = cad_labels(view_state);
        let panes = CadComposedPanes::compose(doc.snapshot, &doc.children);
        let addressed_pane = edit::windows::config::cad_pane_from_view(view_state).ok();
        let selected_count = selected.len();
        let chrome = |mut engagement: WindowEngagement, pane| {
            let objects = &panes.pane(pane).objects;
            if selected_count != 0 && addressed_pane == Some(pane)
                && !semio_s_artifact_cad_cad_kit::cad_has_visible_selection(doc.snapshot, objects, &runtime.view, selected) {
                editor_and_interaction_scope::gate_window_view_catalogue(&mut engagement, view_state);
            }
            with_group_rows(with_plane_options(engagement, &runtime, &doc.snapshot.construction_planes, &doc.snapshot.layers, pane, labels), &runtime, objects, pane, view_state.terminology, view_state.locale)
        };
        HashMap::from([
            (shape::WINDOW_KIND_ID.to_string(), chrome(shape::engagement(&runtime, selected_count, labels, view_state.terminology, view_state.locale), CadPaneId::Shape)),
            (building::WINDOW_KIND_ID.to_string(), chrome(building::engagement(&runtime, selected_count, labels, view_state.terminology, view_state.locale), CadPaneId::Building)),
            (energy::WINDOW_KIND_ID.to_string(), chrome(energy::engagement(&runtime, selected_count, labels, view_state.terminology, view_state.locale), CadPaneId::Energy)),
            (structure_classic::WINDOW_KIND_ID.to_string(), chrome(structure_classic::engagement(&runtime, selected_count, labels, view_state.terminology, view_state.locale), CadPaneId::StructureClassic)),
        ])
    }

    /// 🖼️ The one render implementation both trait entry points share.
    fn render_body(body_key: &str, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, view_state: &ViewModel, transient: &CadWorldWindowTransient, interaction: CadInteractionSnapshot) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let mut view = CadPlayView::of(doc.snapshot, &doc.children, runtime_of(cfg, transient), interaction).with_axes(view_state.terminology, view_state.locale);
        attach_result(&mut view.runtime, doc, view_state);
        let labels = cad_labels(view_state);
        let window_kind_id = match body_key {
            shape::BODY_KEY => shape::WINDOW_KIND_ID,
            building::BODY_KEY => building::WINDOW_KIND_ID,
            energy::BODY_KEY => energy::WINDOW_KIND_ID,
            structure_classic::BODY_KEY => structure_classic::WINDOW_KIND_ID,
            _ => shape::WINDOW_KIND_ID,
        };
        let active_utility = view_state.active_utility_id.as_deref();
        let options = view.runtime.dislocate_options(window_kind_id);
        if let Some(pane) = CadPaneId::all().into_iter().zip(editor_and_interaction_scope::CAD_WORLD_BODY_KEYS).find_map(|(pane, key)| (key == body_key).then_some(pane)) {
            if view.panes.pane(pane).fault.is_some() {
                let notice = cad_fault_notices().iter().find(|(code, _)| *code == "cad.pane.unreadable").map_or("cad.pane.unreadable", |(_, label)| label.resolve(view_state.terminology, view_state.locale));
                return semio_plugin::built_text_to_component_tree(Label::data(notice.replace("{pane}", pane.model_definition_id())));
            }
        }
        let world = CadPaneId::all().into_iter().zip(editor_and_interaction_scope::CAD_WORLD_BODY_KEYS).find(|(_, key)| *key == body_key);
        if let Some(((pane, _), requests)) = world.zip(semio_plugin::WindowResourceRequests::scene(view_state, body_key)) {
            let surface_id = match pane {
                CadPaneId::Shape => shape::SURFACE_ID,
                CadPaneId::Building => building::SURFACE_ID,
                CadPaneId::Energy => energy::SURFACE_ID,
                CadPaneId::StructureClassic => structure_classic::SURFACE_ID,
            };
            return edit::publish_world_scene_for_pane(&view, pane, surface_id, active_utility, options, view_state.terminology, view_state.locale, &requests)
                .and_then(|node| with_operation_progress(node, body_key, doc.operations(), view_state.window_id.as_deref(), view_state.locale))
                .map(semio_plugin::built_to_component_tree);
        }
        match body_key {
            shape::BODY_KEY => shape::render(&view, active_utility, options, view_state.terminology, view_state.locale).and_then(|node| with_operation_progress(node, body_key, doc.operations(), view_state.window_id.as_deref(), view_state.locale)).map(semio_plugin::built_to_component_tree),
            building::BODY_KEY => building::render(&view, active_utility, options, view_state.terminology, view_state.locale).and_then(|node| with_operation_progress(node, body_key, doc.operations(), view_state.window_id.as_deref(), view_state.locale)).map(semio_plugin::built_to_component_tree),
            energy::BODY_KEY => energy::render(&view, active_utility, options, view_state.terminology, view_state.locale).and_then(|node| with_operation_progress(node, body_key, doc.operations(), view_state.window_id.as_deref(), view_state.locale)).map(semio_plugin::built_to_component_tree),
            structure_classic::BODY_KEY => structure_classic::render(&view, active_utility, options, view_state.terminology, view_state.locale).and_then(|node| with_operation_progress(node, body_key, doc.operations(), view_state.window_id.as_deref(), view_state.locale)).map(semio_plugin::built_to_component_tree),
            document::CAD_PLAY_BODY_ARTIFACT => document::build_document_tree(&view, labels, &TreeWindows::for_body(view_state, document::CAD_PLAY_BODY_ARTIFACT)).map(semio_plugin::built_to_component_tree),
            catalogue::CAD_PLAY_BODY_CATALOGUE => {
                let mut views: Vec<(CadPaneId, &str)> = view_state.window_instances.iter().filter_map(|window| cad_pane_of_window(view_state, &window.id).ok().map(|pane| (pane, window.id.as_str()))).collect();
                views.sort_by_key(|(_, window)| view_state.focused_window_id.as_deref() != Some(*window));
                catalogue::build_catalogue_tree(labels, &TreeWindows::for_body(view_state, catalogue::CAD_PLAY_BODY_CATALOGUE), &views).map(semio_plugin::built_to_component_tree)
            }
            inspection::CAD_PLAY_BODY_PROPERTIES => {
                let active_computers = accepted_cad_computer_stat_ids(&cfg.snapshot.contributions_json);
                inspection::build_properties_panel_with_computers(&view, labels, active_utility, &TreeWindows::for_body(view_state, inspection::CAD_PLAY_BODY_PROPERTIES), &active_computers).map(semio_plugin::built_to_component_tree)
            }
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}

//#endregion 🔖️PlayApp

//#region 🔖️WorkingSceneFixtures
/// 🌲️ The Concrete Forest Left example's REAL per-pane object content, built straight from the
/// same fixture JSON `forest_play_scene()`'s (persisted, handle-only) `CadSnapshot` is built from —
/// see `crate::standards::v1::subsets::any::io::geometry_import::forest_pane_bundle`.
/// This is the app-layer `CadWorkingScene` counterpart to `forest_play_scene()`: use `forest_play_scene()`
/// for `drive`/render dispatch (a `CadSnapshot`, composed-child HANDLES only) and this for reading
/// actual object data in tests/render-path exemplars.
pub fn forest_working_scene() -> CadWorkingScene {
    use semio_s_artifact_cad_cad_play::forest_pane_bundle;
    let (objects, geometry) = forest_pane_bundle(CadPaneId::Shape);
    let (building_objects, building_geometry) = forest_pane_bundle(CadPaneId::Building);
    let (energy_objects, energy_geometry) = forest_pane_bundle(CadPaneId::Energy);
    let (structure_classic_objects, structure_classic_geometry) = forest_pane_bundle(CadPaneId::StructureClassic);
    CadWorkingScene {
        objects,
        geometry: Some(geometry),
        building_objects,
        building_geometry: Some(building_geometry),
        energy_objects,
        energy_geometry: Some(energy_geometry),
        structure_classic_objects,
        structure_classic_geometry: Some(structure_classic_geometry),
    }
}

/// 🟦️ The single-box placeholder scene `default_document()`'s `CadSnapshot` used to inline directly
/// (pre-wave-3) — realized now as the app-layer `CadWorkingScene` counterpart: use `default_document()`
/// for `drive`/render dispatch, this for reading its (one, real) object.
pub fn default_working_scene() -> CadWorkingScene {
    CadWorkingScene { objects: vec![make_object_for_typology("spatial.shape.primitive.box", 0, CadPaneId::Shape)], ..CadWorkingScene::default() }
}
//#endregion 🔖️WorkingSceneFixtures

//#region 🧪️Tests

//#endregion 🧪️Tests

//#region 🪢️TaxonomyMounts
#[path = "📚️examples/🎬️demo-session/🦀️.rs"]
pub mod demo_session;

/// 🧪️ The narrow seam of the editor test executables (`🧪️tests/🧩️suites/*`): the few crate-private items their laws read.
pub mod testing {
    pub use semio_s_artifact_cad_cad_kit::artifact_store_preparation::{admit_cad_artifact_mutation, prepare_cad_artifact};
    pub use crate::command_from_action::cad_command_from_action;
    pub use semio_s_artifact_cad_cad_kit::config_store_preparation::{admit_cad_config_mutation, prepare_cad_config, CAD_CONFIG_STORE_MAXIMUM_BYTES};
    pub use crate::editor_and_interaction_scope::{cad_interaction_scope, CAD_WORLD_BODY_KEYS};
    pub use crate::media_export_job::CadMediaWork;
    pub use crate::retained_command_tools::{CAD_PICKER_STEP_WORK, cad_child_edit_fault, CadRetainedCommandJobFactory, CAD_CHILD_EDIT_AUTHORITY_REFUSED, CAD_CHILD_EDIT_CHILD_STALE, CAD_CHILD_EDIT_PANE_UNCOMPOSED, CAD_RETAINED_CHILD_EDIT_TOOL_IDS, CAD_RETAINED_COMMAND_SCHEMA, CAD_RETAINED_PUBLICATION_CONTRACTS, CAD_RETAINED_RAW_BYTES, CAD_RETAINED_TOOL_IDS};

    /// 🗺️ The bytes the bundled forest document's own spatial export writes into a file: its whole model space, or only its first modelled object when `selected`, exactly what `saveInPlay` and `saveSelected` download.
    pub fn cad_forest_spatial_export_bytes(selected: bool) -> Result<Vec<u8>, semio_plugin::Fault> {
        let document = crate::forest_play_scene();
        let children = semio_plugin::ChildContentView::default();
        let mut view = crate::CadPlayView::of(&document, &children, crate::CadPlayRuntime::default(), crate::CadInteractionSnapshot::default());
        let (mode, pane) = if selected {
            let pane = crate::CadPaneId::all().into_iter().find(|pane| view.panes.pane(*pane).objects.iter().any(|object| !object.primitives.is_empty())).ok_or_else(|| semio_plugin::Fault::from("the forest document has no modelled object"))?;
            let id = view.panes.pane(pane).objects.iter().find(|object| !object.primitives.is_empty()).map(|object| object.id.clone()).ok_or_else(|| semio_plugin::Fault::from("the forest document has no modelled object"))?;
            view.interaction.ids.push(id);
            ("selected", Some(pane))
        } else {
            ("modelspace", None)
        };
        let export = semio_s_artifact_cad_cad_kit::export_spatial_json(&view, &children, mode, pane)?;
        Ok(semio_framework_pack_json::to_json_string(&export).into_bytes())
    }
}
//#endregion 🪢️TaxonomyMounts
