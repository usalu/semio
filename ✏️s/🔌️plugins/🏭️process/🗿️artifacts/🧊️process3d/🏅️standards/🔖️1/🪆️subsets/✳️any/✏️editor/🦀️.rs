//! 🖥️ Process 3d play app — the `ArtifactEditor` impl (dispatch-only), the aggregated command enum and
//! the manifest stitch.
//!
//! Everything substantive lives in a taxonomy node: command bodies in `🎮️commands/*`, the workpiece
//! window's render/engagement in `🎭️modes/✏️edit/🪟️windows/🪚️workpiece`, panel trees in `📌️panels/*`,
//! labels in `🦀️terminology.rs`, view state in `🦀️config.rs`, shared compute in the artifact's `⚙️engine`.
//! This file is a routing table: `handle` → `Process3dCommand::dispatch`, `render` → body-key → node,
//! and a `🔖️Manifest` region that calls one `definition()` per node.
//!
//! 🧪️ B1: `Process3dPlayApp` is a unit struct — every former `Process3dRuntime` field (selection, hover,
//! face pick, selection method, engagement input, camera, sun) lives in `config::Process3dConfig`,
//! written via `config::Process3dConfigMutation`s; every action dispatches through the single typed
//! `Process3dCommand` channel via `ArtifactEditor::handle`.
#![cfg_attr(test, recursion_limit = "512")]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

//#region 🧩️Modules
#[path = "."]
pub mod examples {
    #[path = "."]
    pub mod demo_session {
        #[path = "📚️examples/🎬️demo-session/🦀️.rs"]
        mod component;
        pub use component::*;
    }
}
//#endregion 🧩️Modules

use semio_s_artifact_process_process3d_commands::{camera, contribution, cursor, document, engagement, inspector, media, pieces, step, stock, sun, workshop, world};
use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation, PROCESS3D_DEFAULT_UTILITY, Process3dConfigSetCamera, Process3dConfigSetContributions, Process3dConfigSetCursor, Process3dConfigSetEngagementInput, Process3dConfigSetSun, Process3dConfigSetUtilityRequest};
use semio_s_artifact_process_process3d_modes as edit;
use semio_s_artifact_process_process3d_modes::windows::workpiece;
use semio_s_artifact_process_process3d_panels::{catalogue, document as document_panel, inspection, workshop as workshop_panel};
use semio_s_artifact_process_process3d_presence::{Process3dPresence, Process3dPresenceMutation};
use semio_s_artifact_process_process3d_kit::{editor::process3d::terminology::process3d_labels, internal_action, internal_command, process3d_action_fault, process3d_interaction_definition, installable_contributions, reset_process3d_document_effect, PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES, PROCESS3D_EXAMPLE_CONCRETE_FOREST, PROCESS3D_EXAMPLE_PLATE, PROCESS3D_EXAMPLE_DEMO, PROCESS3D_INTERACTION_DOMAIN};
use semio_s_artifact_process_process3d_kit::Process3dDispatchCtx;
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use semio_framework_artifact_reference::io::text::artifact_reference::ArtifactReferenceText as _;
use semio_s_artifact_process_process3d_model::{snapshot::Capability, snapshot::CapabilityRule, snapshot::MachineCatalog, snapshot::MachineCatalogs, snapshot::MeasureRecipe, snapshot::Process3dSnapshot, snapshot::ProcessMeasure, snapshot::ProcessStep, snapshot::StepOrigin, snapshot::Stock, snapshot::WorkingSolid, snapshot::WorkshopMachine};
use semio_framework::kernel::Effect;
use semio_framework::{DslValue, InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory, ToolJobFactoryError};
use semio_framework_job::InteractiveJobCloseStep;
use semio_plugin::retained_command::{ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionDefinition;
use semio_plugin::ActionKind;
use semio_plugin::AppActionRegistry;
use semio_plugin::AppDefinition;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactKindSpec;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactView;
use semio_plugin::CommandDefinition;
use semio_plugin::ConfigView;
use semio_plugin::ContextMenuItemSpec;
use semio_plugin::ContextMenuRequest;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::FaultCode;
use semio_plugin::FaultOrigin;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_plugin::InteractionRef;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_plugin::Menu;
use semio_plugin::MergeMode;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::OsMediaCapability;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::UtilityCategory;
use semio_plugin::UtilityDefinition;
use semio_plugin::WindowMeasure;
use std::collections::HashMap;
use pack::snapshot::ArtifactPack;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Constants

pub use catalogue::PROCESS_3D_PLAY_BODY_CATALOGUE;
pub use document_panel::PROCESS_3D_PLAY_BODY_ARTIFACT;
pub use inspection::PROCESS_3D_PLAY_BODY_INSPECTION;
pub use workpiece::PROCESS_3D_PLAY_BODY_MAIN;
pub use workshop_panel::PROCESS_3D_PLAY_BODY_WORKSHOP;

//#endregion 🔖️Constants

//#region 🔖️Commands

// 🧷️ `app_commands!` addresses each payload module by a single identifier, so every `🎮️commands/*`
// payload module is imported here under its own flat name.
use camera::set_camera;
use contribution::set_contributions;
use cursor::{set_cursor, step_cursor, step_cursor_back, step_cursor_forward};
use document::{set_active_example, set_snapshot};
use engagement::{engagement_abort, engagement_input, engagement_submit};
use inspector::patch_inspector;
use media::{export_model, import_model_file, load_model_request};
use pieces::{delete_branch, isolate_piece, rename_step_label, select_piece, show_all_pieces, show_state_after_step};
use step::{arm_palletize_layer, add_palletize_layer, arm_wall_saw_panel, add_wall_saw_panel, arm_orbital_sand, add_orbital_sand, arm_diamond_power_crosscut, add_angle_grinder_parting, arm_angle_grinder_parting, add_floor_saw_crosscut, arm_floor_saw_crosscut, add_rotary_hammer_anchor_bore, arm_rotary_hammer_anchor_bore, add_cnc_router_slot_route, arm_cnc_router_slot_route, add_curing_compound_spray, arm_curing_compound_spray, add_pillar_counterbore, arm_pillar_counterbore, add_hollow_chisel_mortise, arm_hollow_chisel_mortise, add_nail_gun_contact, arm_nail_gun_contact, add_screw_gun_drive, arm_screw_gun_drive, add_diamond_power_crosscut, add_sliding_miter, add_table_rip, add_diamond_wire_crosscut, add_plunge_groove, add_routed_pass, add_step, drop_step, move_step, place_member, move_member, remove_selected_step, remove_step, set_step_enabled, update_step};
use stock::set_stock;
use sun::{set_sun_azimuth, set_sun_elevation, set_sun_intensity, toggle_sun};
use workshop::{add_workshop_machine, remove_workshop_machine, update_workshop_machine};
use world::{place_capability, world_pointer_down, world_pointer_move};
#[path = "🫧️transient/👆️placement/🦀️.rs"]
mod placement_hover;
#[path = "🌱️initialization/🦀️.rs"]
mod initialization;
pub use initialization::{Process3dConfigGenesis, Process3dInstanceDeclarations, Process3dNativeRegistration};
//#endregion 🔖️Commands

//#region 🔖️Commands
semio_plugin::app_commands! {
    /// 🎯️ `Process3dPlayApp::Command` — the SOLE dispatch surface for process3d's own behavior, assembled
    /// from the `🎮️commands/*` payload modules. Each row states BOTH the manifest action id
    /// (`command_id()`) and the `dsl` wire keyword (the kebab `#[dsl(key = ..)]` the codec uses) — copied
    /// verbatim from the pre-migration `Process3dCommand`/`command_id()` match. **Row order is the binary
    /// variant ordinal: appending is safe, reordering is a wire-format break.**
    pub enum Process3dCommand for Process3dSnapshot, Process3dMutation, Process3dConfig, Process3dConfigMutation, ctx = Process3dDispatchCtx<'_> {
        "setSnapshot" as "document" => set_snapshot::SetDocument,
        "setActiveExample" as "active-example" => set_active_example::SetActiveExample,
        "addStep" as "add-step" => add_step::AddStep,
        "addWorkshopMachine" as "add-workshop-machine" => add_workshop_machine::AddWorkshopMachine,
        "removeWorkshopMachine" as "remove-workshop-machine" => remove_workshop_machine::RemoveWorkshopMachine,
        "updateWorkshopMachine" as "update-workshop-machine" => update_workshop_machine::UpdateWorkshopMachine,
        "removeStep" as "remove-step" => remove_step::RemoveStep,
        "removeSelectedStep" as "remove-selected-step" => remove_selected_step::RemoveSelectedStep,
        "moveStep" as "move-step" => move_step::MoveStep,
        "dropStep" as "drop-step" => drop_step::DropStep,
        "updateStep" as "update-step" => update_step::UpdateStep,
        "setStepEnabled" as "set-step-enabled" => set_step_enabled::SetStepEnabled,
        "setStock" as "stock" => set_stock::SetStock,
        "patchInspector" as "patch-inspector" => patch_inspector::PatchInspector,
        "setCursor" as "cursor" => set_cursor::SetCursor,
        "stepCursor" as "step-cursor" => step_cursor::StepCursor,
        "stepCursorBack" as "step-cursor-back" => step_cursor_back::StepCursorBack,
        "stepCursorForward" as "step-cursor-forward" => step_cursor_forward::StepCursorForward,
        "engagementSubmit" as "engagement-submit" => engagement_submit::EngagementSubmit,
        "worldPointerDown" as "world-pointer-down" => world_pointer_down::WorldPointerDown,
        "importModelFile" as "import-model-file" => import_model_file::ImportModelFile,
        "engagementInput" as "engagement-input" => engagement_input::EngagementInput,
        "engagementAbort" as "engagement-abort" => engagement_abort::EngagementAbort,
        "setCamera" as "camera" => set_camera::SetCamera,
        "toggleSun" as "toggle-sun" => toggle_sun::ToggleSun,
        "setSunAzimuth" as "sun-azimuth" => set_sun_azimuth::SetSunAzimuth,
        "setSunElevation" as "sun-elevation" => set_sun_elevation::SetSunElevation,
        "setSunIntensity" as "sun-intensity" => set_sun_intensity::SetSunIntensity,
        "setContributions" as "contributions" => set_contributions::SetContributions,
        "exportModel" as "export-model" => export_model::ExportModel,
        "loadModelRequest" as "load-model-request" => load_model_request::LoadModelRequest,
        "worldPointerMove" as "world-pointer-move" => world_pointer_move::WorldPointerMove,
        "placeCapability" as "place-capability" => place_capability::PlaceCapability,
        "selectPiece" as "select-piece" => select_piece::SelectPiece,
        "isolatePiece" as "isolate-piece" => isolate_piece::IsolatePiece,
        "showAllPieces" as "show-all-pieces" => show_all_pieces::ShowAllPieces,
        "renameStep" as "rename-step" => rename_step_label::RenameStepLabel,
        "showStateAfterStep" as "show-state-after-step" => show_state_after_step::ShowStateAfterStep,
        "deleteBranch" as "delete-branch" => delete_branch::DeleteBranch,
        "addRoutedPass" as "add-routed-pass" => add_routed_pass::AddRoutedPass,
        "placeMember" as "place-member" => place_member::PlaceMember,
        "moveMember" as "move-member" => move_member::MoveMember,
        "addPlungeGroove" as "add-plunge-groove" => add_plunge_groove::AddPlungeGroove,
        "addDiamondWireCrosscut" as "add-diamond-wire-crosscut" => add_diamond_wire_crosscut::AddDiamondWireCrosscut,
        "addTableRip" as "add-table-rip" => add_table_rip::AddTableRip,
        "addDiamondPowerCrosscut" as "add-diamond-power-crosscut" => add_diamond_power_crosscut::AddDiamondPowerCrosscut,
        "addNailGunContact" as "add-nail-gun-contact" => add_nail_gun_contact::AddNailGunContact,
        "armNailGunContact" as "arm-nail-gun-contact" => arm_nail_gun_contact::ArmNailGunContact,
        "addScrewGunDrive" as "add-screw-gun-drive" => add_screw_gun_drive::AddScrewGunDrive,
        "armScrewGunDrive" as "arm-screw-gun-drive" => arm_screw_gun_drive::ArmScrewGunDrive,
        "addHollowChiselMortise" as "add-hollow-chisel-mortise" => add_hollow_chisel_mortise::AddHollowChiselMortise,
        "armHollowChiselMortise" as "arm-hollow-chisel-mortise" => arm_hollow_chisel_mortise::ArmHollowChiselMortise,
        "addPillarCounterbore" as "add-pillar-counterbore" => add_pillar_counterbore::AddPillarCounterbore,
        "armPillarCounterbore" as "arm-pillar-counterbore" => arm_pillar_counterbore::ArmPillarCounterbore,
        "addAngleGrinderParting" as "add-angle-grinder-parting" => add_angle_grinder_parting::AddAngleGrinderParting,
        "addFloorSawCrosscut" as "add-floor-saw-crosscut" => add_floor_saw_crosscut::AddFloorSawCrosscut,
        "addCuringCompoundSpray" as "add-curing-compound-spray" => add_curing_compound_spray::AddCuringCompoundSpray,
        "armAngleGrinderParting" as "arm-angle-grinder-parting" => arm_angle_grinder_parting::ArmAngleGrinderParting,
        "armFloorSawCrosscut" as "arm-floor-saw-crosscut" => arm_floor_saw_crosscut::ArmFloorSawCrosscut,
        "armCuringCompoundSpray" as "arm-curing-compound-spray" => arm_curing_compound_spray::ArmCuringCompoundSpray,
        "armDiamondPowerCrosscut" as "arm-diamond-power-crosscut" => arm_diamond_power_crosscut::ArmDiamondPowerCrosscut,
        "addWallSawPanel" as "add-wall-saw-panel" => add_wall_saw_panel::AddWallSawPanel,
        "addPalletizeLayer" as "add-palletize-layer" => add_palletize_layer::AddPalletizeLayer,
        "armPalletizeLayer" as "arm-palletize-layer" => arm_palletize_layer::ArmPalletizeLayer,
        "armWallSawPanel" as "arm-wall-saw-panel" => arm_wall_saw_panel::ArmWallSawPanel,
        "addOrbitalSand" as "add-orbital-sand" => add_orbital_sand::AddOrbitalSand,
        "armOrbitalSand" as "arm-orbital-sand" => arm_orbital_sand::ArmOrbitalSand,
        "addSlidingMiter" as "add-sliding-miter" => add_sliding_miter::AddSlidingMiter,
        "addRotaryHammerAnchorBore" as "add-rotary-hammer-anchor-bore" => add_rotary_hammer_anchor_bore::AddRotaryHammerAnchorBore,
        "armRotaryHammerAnchorBore" as "arm-rotary-hammer-anchor-bore" => arm_rotary_hammer_anchor_bore::ArmRotaryHammerAnchorBore,
        "addCncRouterSlotRoute" as "add-cnc-router-slot-route" => add_cnc_router_slot_route::AddCncRouterSlotRoute,
        "armCncRouterSlotRoute" as "arm-cnc-router-slot-route" => arm_cnc_router_slot_route::ArmCncRouterSlotRoute,
    }
}
//#endregion 🔖️Commands
//#region 🔖️Process3dPlayApp
/// 🧪️ B1: unit struct — every former `Process3dRuntime` field now lives in `config::Process3dConfig`
/// (see `ArtifactEditor::Config`), written through `config::Process3dConfigMutation`s.
#[derive(Default)]
pub struct Process3dPlayApp;

#[path = "🧵️retained-commands/🦀️.rs"]
mod retained_commands;
pub(crate) use retained_commands::*;

#[path = "📬️store-preparation/🦀️.rs"]
mod store_preparation;
pub(crate) use store_preparation::*;

//#region 🧾️ProofCatalogs
struct Process3dBoundedProofs;
impl Process3dBoundedProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Process3dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.process.process3d@1/*#editor",
        artifact_schema: "process.3d",
        factory: "Process3dBoundedCommandJobFactory",
        factory_type: Process3dBoundedCommandJobFactory,
        tools: {
            "engagementAbort" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "setCamera" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "loadModelRequest" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "setSnapshot" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "setActiveExample" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addStep" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addWorkshopMachine" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "removeWorkshopMachine" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "updateWorkshopMachine" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "removeStep" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "removeSelectedStep" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "moveStep" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "dropStep" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "updateStep" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "setStepEnabled" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "setStock" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "patchInspector" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "engagementSubmit" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "worldPointerDown" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "worldPointerMove" => process3d_bounded_contract(),
            "placeCapability" => process3d_bounded_contract(),
            "selectPiece" => process3d_bounded_contract(),
            "isolatePiece" => process3d_bounded_contract(),
            "showAllPieces" => process3d_bounded_contract(),
            "renameStep" => process3d_bounded_contract(),
            "showStateAfterStep" => process3d_bounded_contract(),
            "deleteBranch" => process3d_bounded_contract(),
            "addRoutedPass" => process3d_bounded_contract(),
            "placeMember" => process3d_bounded_contract(),
            "moveMember" => process3d_bounded_contract(),
            "addPlungeGroove" => process3d_bounded_contract(),
            "addDiamondWireCrosscut" => process3d_bounded_contract(),
            "addTableRip" => process3d_bounded_contract(),
            "addDiamondPowerCrosscut" => process3d_bounded_contract(),
            "addNailGunContact" => process3d_bounded_contract(),
            "armNailGunContact" => process3d_bounded_contract(),
            "addScrewGunDrive" => process3d_bounded_contract(),
            "armScrewGunDrive" => process3d_bounded_contract(),
            "addHollowChiselMortise" => process3d_bounded_contract(),
            "armHollowChiselMortise" => process3d_bounded_contract(),
            "addPillarCounterbore" => process3d_bounded_contract(),
            "armPillarCounterbore" => process3d_bounded_contract(),
            "addAngleGrinderParting" => process3d_bounded_contract(),
            "addFloorSawCrosscut" => process3d_bounded_contract(),
            "addCuringCompoundSpray" => process3d_bounded_contract(),
            "armAngleGrinderParting" => process3d_bounded_contract(),
            "armFloorSawCrosscut" => process3d_bounded_contract(),
            "armCuringCompoundSpray" => process3d_bounded_contract(),
            "armDiamondPowerCrosscut" => process3d_bounded_contract(),
            "addWallSawPanel" => process3d_bounded_contract(),
            "addPalletizeLayer" => process3d_bounded_contract(),
            "armPalletizeLayer" => process3d_bounded_contract(),
            "armWallSawPanel" => process3d_bounded_contract(),
            "addOrbitalSand" => process3d_bounded_contract(),
            "armOrbitalSand" => process3d_bounded_contract(),
            "addSlidingMiter" => process3d_bounded_contract(),
            "addRotaryHammerAnchorBore" => process3d_bounded_contract(),
            "armRotaryHammerAnchorBore" => process3d_bounded_contract(),
            "addCncRouterSlotRoute" => process3d_bounded_contract(),
            "armCncRouterSlotRoute" => process3d_bounded_contract(),


            "exportModel" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "setCursor" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "stepCursor" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "stepCursorBack" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "stepCursorForward" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
        }
    }
}

struct Process3dModelImportProofs;
impl Process3dModelImportProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Process3dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.process.process3d@1/*#editor",
        artifact_schema: "process.3d",
        factory: "Process3dModelImportJobFactory",
        factory_type: Process3dModelImportJobFactory,
        tools: { "importModelFile" => process3d_model_import_contract(), }
    }
}

struct Process3dResumableProofs;
impl Process3dResumableProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Process3dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.process.process3d@1/*#editor",
        artifact_schema: "process.3d",
        factory: "Process3dResumableCommandJobFactory",
        factory_type: Process3dResumableCommandJobFactory,
        tools: {
            "engagementInput" => process3d_resumable_contract(),
            "toggleSun" => process3d_resumable_contract(),
            "setSunAzimuth" => process3d_resumable_contract(),
            "setSunElevation" => process3d_resumable_contract(),
            "setSunIntensity" => process3d_resumable_contract(),
            "setContributions" => process3d_resumable_contract(),
        }
    }
}
//#endregion 🧾️ProofCatalogs

#[path = "🪟️editor-impl/🦀️.rs"]
mod editor_impl;
use editor_impl::*;

//#endregion 🔖️Process3dPlayApp

//#region 🔖️Manifest
/// 🧱️ The manifest stitch: one call per taxonomy node, each sourced from that node's own `definition()`.
/// Only the leaf action/keybinding declarations (which have no dedicated `_def` passthrough) are written
/// out inline. `WindowKindDefinition.options.measures` stays empty: measures are config-derived per
/// frame by `ArtifactEditor::window_measures`, never frozen into the manifest.
pub fn create_process3d_app() -> AppDefinition {
    semio_s_artifact_process_process3d_kit::declare_piece_actions!(Editor::builder(semio_s_artifact_process_process3d_model::snapshot::PROCESS3D_DIALECT)
            .command({
                let mut definition = CommandDefinition { in_palette: false, ..CommandDefinition::bounded_catalog("setContributions", LocalizedLabel::native("Set Contributions", "Beiträge festlegen"), "host", ActionKind::View).with_args([ActionArgDef::text("json", LocalizedLabel::native("Contributions", "Beiträge")), ActionArgDef::index("unit", LocalizedLabel::native("Unit", "Einheit")), ActionArgDef::index("unitCount", LocalizedLabel::native("Unit Count", "Einheitenanzahl"))]) };
                definition.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
                definition
            })
            .document(["semio", "process", "3d"])
            .terminology("reuse")
            .terminology_document("reuse", [LocalizedLabel::native("Designing with Existing Stock", "Entwerfen mit Bestand"), LocalizedLabel::native("Edit", "Bearbeiten")])
            .artifact_kind(ArtifactKindSpec {
                id: "3d.process".into(),
                label: LocalizedLabel::native("3D Process", "3D-Prozess"),
                source_format: "process.3d".into(),
                component_kind: "process3d".into(),
                dimension: "3d".into(),
                media_capability: OsMediaCapability::Brep,
                media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Brep },
                schema: "process.3d".into(),
                export_formats: vec![],
                import_formats: vec![],
                export_stdio_kinds: vec!["stdio.step".into(), "stdio.obj".into(), "stdio.stl".into(), "stdio.gltf".into()],
                import_stdio_kinds: semio_s_artifact_process_process3d_io::process3d_model_import_stdio_kinds(),
            })
            .icon_id("hammer")
            .mode_def(edit::definition())
            .default_mode_id(edit::PROCESS3D_MODE_EDIT)
            .window_kind_def(workpiece::definition())
            .default_layout(edit::layout())
            .panel_tab_def(document_panel::definition())
            .panel_tab_def(catalogue::definition())
            .panel_tab_def(workshop_panel::definition())
            .panel_tab_def(inspection::definition())
            .mutation_command("addStep", LocalizedLabel::native("Add Step", "Schritt hinzufügen"), "document")
            .action_with(internal_action("placeCapability", LocalizedLabel::native("Place capability", "Fähigkeit platzieren"), ActionKind::View))
            .action_args("placeCapability", vec![
                ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required(),
                ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required(),
                ActionArgDef::text("pieceId", LocalizedLabel::native("Piece", "Teil")),
            ])
            .mutation_command("setStock", LocalizedLabel::native("Set Stock", "Rohteil festlegen"), "document")
            .mutation_command("setActiveExample", LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document")
            .action_destructive("setActiveExample")
            .mutation_command("removeSelectedStep", LocalizedLabel::native("Remove Selected Step", "Ausgewählten Schritt entfernen"), "document")
            .action_destructive("removeSelectedStep")
            .shell_command("exportModel", LocalizedLabel::native("Export Model", "Modell exportieren"), "transfer")
            .action_destructive("exportModel")
            .shell_command("loadModelRequest", LocalizedLabel::native("Load Model…", "Modell laden…"), "transfer")
            .command(internal_command("setSnapshot", LocalizedLabel::native("Set Document", "Dokument festlegen"), "document", ActionKind::Mutation))
            .action_destructive("setSnapshot")
            .command(internal_command("addWorkshopMachine", LocalizedLabel::native("Add Machine", "Maschine hinzufügen"), "document", ActionKind::Mutation))
            .command(internal_command("removeWorkshopMachine", LocalizedLabel::native("Remove Machine", "Maschine entfernen"), "document", ActionKind::Mutation))
            .action_destructive("removeWorkshopMachine")
            .command(internal_command("updateWorkshopMachine", LocalizedLabel::native("Update Machine", "Maschine aktualisieren"), "document", ActionKind::Mutation))
            .command(internal_command("importModelFile", LocalizedLabel::native("Import Model File", "Modelldatei importieren"), "transfer", ActionKind::Mutation))
            .command(internal_command("removeStep", LocalizedLabel::native("Remove Step", "Schritt entfernen"), "document", ActionKind::Mutation))
            .action_destructive("removeStep")
            .command(internal_command("moveStep", LocalizedLabel::native("Move Step", "Schritt verschieben"), "document", ActionKind::Mutation))
            .action_with(internal_action("dropStep", LocalizedLabel::native("Drop Step", "Schritt ablegen"), ActionKind::Mutation))
            .command(internal_command("updateStep", LocalizedLabel::native("Update Step", "Schritt aktualisieren"), "document", ActionKind::Mutation))
            .command(internal_command("setStepEnabled", LocalizedLabel::native("Set Step Enabled", "Schrittaktivierung festlegen"), "document", ActionKind::Mutation))
            .command(internal_command("patchInspector", LocalizedLabel::native("Patch Inspector", "Inspektor aktualisieren"), "document", ActionKind::Mutation))
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("worldPointerDown", LocalizedLabel::native("World Pointer Down", "Welt-Zeiger gedrückt"), ActionKind::Mutation, "mouse-pointer") })
            .action_audience("worldPointerDown", semio_plugin::CapabilityAudience::Input)
            .action_args("worldPointerDown", vec![ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required()])
            .action_with(internal_action("worldPointerMove", LocalizedLabel::native("World Pointer Move", "Welt-Zeiger bewegt"), ActionKind::View))
            .action_audience("worldPointerMove", semio_plugin::CapabilityAudience::Input)
            .action_args("worldPointerMove", vec![ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required()])
            .action_with(internal_action("setCursor", LocalizedLabel::native("Set Cursor", "Cursor festlegen"), ActionKind::View))
            .action_with(internal_action("stepCursor", LocalizedLabel::native("Step Cursor", "Cursor schrittweise bewegen"), ActionKind::View))
            .action_with(internal_action("stepCursorBack", LocalizedLabel::native("Step Cursor Back", "Cursor zurück"), ActionKind::View))
            .action_with(internal_action("stepCursorForward", LocalizedLabel::native("Step Cursor Forward", "Cursor vorwärts"), ActionKind::View))
            .action_with(internal_action("engagementSubmit", LocalizedLabel::native("Engagement Submit", "Eingabe bestätigen"), ActionKind::View))
            .action_audience("engagementSubmit", semio_plugin::CapabilityAudience::Input)
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("engagementInput", LocalizedLabel::native("Engagement Input", "Eingabe"), ActionKind::View, "hand") })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("engagementAbort", LocalizedLabel::native("Engagement Abort", "Eingabe abbrechen"), ActionKind::View, "hand") })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("setCamera", LocalizedLabel::native("Set Camera", "Kamera festlegen"), ActionKind::View, "camera") })
            .action_args("setCamera", vec![ActionArgDef::object("camera", LocalizedLabel::native("Camera", "Kamera"), vec![
                ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required(),
                ActionArgDef::vector("target", LocalizedLabel::native("Target", "Ziel"), 3).required(),
                ActionArgDef::number("fov", LocalizedLabel::native("Field of View", "Sichtfeld")),
            ]).required()])
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("toggleSun", LocalizedLabel::native("Toggle Sun", "Sonne umschalten"), ActionKind::View, "sun") })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("setSunAzimuth", LocalizedLabel::native("Set Sun Azimuth", "Sonnenazimut festlegen"), ActionKind::View, "sun") })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("setSunElevation", LocalizedLabel::native("Set Sun Elevation", "Sonnenhöhe festlegen"), ActionKind::View, "sun") })
            .action_with(ActionDefinition { in_palette: false, ..ActionDefinition::new("setSunIntensity", LocalizedLabel::native("Set Sun Intensity", "Sonnenintensität festlegen"), ActionKind::View, "sun") })
            .command_args("addStep", vec![
                ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required(),
                ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required(),
                ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3),
            ])
            .command_args("setStepEnabled", vec![
                ActionArgDef::text("id", LocalizedLabel::native("Step", "Schritt")).required(),
                ActionArgDef::toggle("enabled", LocalizedLabel::native("Enabled", "Aktiviert")).required(),
            ])
            .command_args("setStock", vec![
                ActionArgDef::select("kind", LocalizedLabel::native("Kind", "Art"), vec![
                    ActionArgOption::new("box", LocalizedLabel::native("Box", "Quader")),
                    ActionArgOption::new("plate", LocalizedLabel::native("Plate", "Platte")),
                    ActionArgOption::new("cylinder", LocalizedLabel::native("Cylinder", "Zylinder")),
                    ActionArgOption::new("sphere", LocalizedLabel::native("Sphere", "Kugel")),
                ]).default_value(&"box"),
                ActionArgDef::select("material", LocalizedLabel::native("Material", "Material"), vec![
                    ActionArgOption::new("unspecified", LocalizedLabel::native("Unspecified", "Nicht angegeben")),
                    ActionArgOption::new("timber", LocalizedLabel::native("Timber", "Holz")),
                    ActionArgOption::new("concrete", LocalizedLabel::native("Concrete", "Beton")),
                    ActionArgOption::new("freshConcrete", LocalizedLabel::native("Fresh concrete", "Frischbeton")),
                    ActionArgOption::new("mildSteel", LocalizedLabel::native("Mild steel", "Baustahl")),
                ]).default_value(&"unspecified"),
            ])
            .command_args("setActiveExample", vec![
                ActionArgDef::select("exampleId", LocalizedLabel::native("Example", "Beispiel"), vec![
                    ActionArgOption::new(PROCESS3D_EXAMPLE_DEMO, LocalizedLabel::native("Timber Beam Joinery", "Holzbalkenverbindung")),
                    ActionArgOption::new(PROCESS3D_EXAMPLE_PLATE, LocalizedLabel::native("Drilled Plate", "Gebohrte Platte")),
                    ActionArgOption::new(PROCESS3D_EXAMPLE_CONCRETE_FOREST, LocalizedLabel::native("Concrete Forest", "Betonwald")),
                ]).required().default_value(&PROCESS3D_EXAMPLE_DEMO),
            ])
            .command_args("setSnapshot", vec![ActionArgDef::json_text("json", LocalizedLabel::native("Document", "Dokument")).required()])
            .command_args("addWorkshopMachine", vec![ActionArgDef::text("catalogId", LocalizedLabel::native("Catalogue Entry", "Katalogeintrag")).required(), ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required()])
            .command_args("removeWorkshopMachine", vec![ActionArgDef::text("id", LocalizedLabel::native("Machine", "Maschine")).required()])
            .command_args("updateWorkshopMachine", vec![ActionArgDef::object("machine", LocalizedLabel::native("Machine", "Maschine"), vec![ActionArgDef::text("id", LocalizedLabel::native("Id", "Id")).required(), ActionArgDef::text("label", LocalizedLabel::native("Name", "Name")).required(), ActionArgDef::text("iconId", LocalizedLabel::native("Icon", "Symbol")).required()]).required()])
            .command_args("removeStep", vec![ActionArgDef::text("id", LocalizedLabel::native("Step", "Schritt")).required()])
            .command_args("moveStep", vec![ActionArgDef::text("id", LocalizedLabel::native("Step", "Schritt")).required(), ActionArgDef::index("index", LocalizedLabel::native("Index", "Index")).required()])
            .action_args("dropStep", vec![ActionArgDef::text("documentId", LocalizedLabel::native("Source artifact of a drag", "Quellartefakt eines Ziehvorgangs")), ActionArgDef::text("stepId", LocalizedLabel::native("Step", "Schritt")).required(), ActionArgDef::text("targetId", LocalizedLabel::native("Target", "Ziel")).required(), ActionArgDef::text("dropPosition", LocalizedLabel::native("Drop Position", "Ablageposition")).required()])
            .command_args("updateStep", vec![ActionArgDef::json_text("stepJson", LocalizedLabel::native("Step", "Schritt")).required()])
            .command_args("patchInspector", vec![ActionArgDef::text("target", LocalizedLabel::native("Target", "Ziel")).required(), ActionArgDef::text("field", LocalizedLabel::native("Field", "Feld")).required(), ActionArgDef::text("value", LocalizedLabel::native("Value", "Wert")).required()])
            .action_args("stepCursor", vec![ActionArgDef::number("delta", LocalizedLabel::native("Delta", "Differenz")).required()])
            .command_args("importModelFile", vec![ActionArgDef::text("name", LocalizedLabel::native("Name", "Name")).required(), ActionArgDef::text("payload", LocalizedLabel::native("Payload", "Inhalt")).required()])
            .action_args("engagementInput", vec![ActionArgDef::text("value", LocalizedLabel::native("Value", "Wert")).required()])
            .action_args("setSunAzimuth", vec![ActionArgDef::number("value", LocalizedLabel::native("Azimuth", "Azimut")).required()])
            .action_args("setSunElevation", vec![ActionArgDef::number("value", LocalizedLabel::native("Elevation", "Höhe")).required()])
            .action_args("setSunIntensity", vec![ActionArgDef::number("value", LocalizedLabel::native("Intensity", "Intensität")).required()])
            .command_args("setContributions", vec![ActionArgDef::json_text("json", LocalizedLabel::native("Contributions", "Beiträge")).required(), ActionArgDef::index("unit", LocalizedLabel::native("Unit", "Einheit")), ActionArgDef::index("unitCount", LocalizedLabel::native("Unit Count", "Einheitenanzahl"))])
            .command_args("exportModel", vec![
                ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), vec![
                    ActionArgOption::new("step", LocalizedLabel::native("STEP", "STEP")),
                    ActionArgOption::new("obj", LocalizedLabel::native("OBJ", "OBJ")),
                    ActionArgOption::new("stl", LocalizedLabel::native("STL", "STL")),
                    ActionArgOption::new("glb", LocalizedLabel::native("GLB", "GLB")),
                ]).required().default_value(&"step"),
            ])
            .utility(UtilityDefinition { category: Some(UtilityCategory::Selection), allows_actions_while_active: true, ..UtilityDefinition::new("select", LocalizedLabel::native("Select", "Auswählen"), "mouse-pointer") })
            .utility(UtilityDefinition { category: Some(UtilityCategory::Utilities), ..UtilityDefinition::new("cut", LocalizedLabel::native("Cut", "Schneiden"), "scissors") })
            .utility(UtilityDefinition { category: Some(UtilityCategory::Utilities), ..UtilityDefinition::new("drill", LocalizedLabel::native("Drill", "Bohren"), "circle-dot") })
            .utility(UtilityDefinition { category: Some(UtilityCategory::Utilities), ..UtilityDefinition::new("attach", LocalizedLabel::native("Attach", "Anbauen"), "plus") })
            .window_kind_utilities(workpiece::PROCESS_3D_PLAY_WINDOW_MAIN, vec!["select".into(), "cut".into(), "drill".into(), "attach".into()])
            .window_kind_initial_utility(workpiece::PROCESS_3D_PLAY_WINDOW_MAIN, "select")
            .interaction(process3d_interaction_definition())
            .window_kind_interactions(workpiece::PROCESS_3D_PLAY_WINDOW_MAIN, vec![InteractionRef::new(PROCESS3D_INTERACTION_DOMAIN)])
            .keybinding("mod+z", "undo")
            .keybinding("mod+shift+z", "redo")
            .keybinding("[", "stepCursorBack")
            .keybinding("]", "stepCursorForward")
            .keybinding("escape", "engagementAbort")
            .keybinding("delete", "removeSelectedStep")
            .keybinding("backspace", "removeSelectedStep")
            .config(Process3dPlayApp::config_spec())
            .io(process3d_io())
            .action_describe("addStep", LocalizedLabel::native("Adds a process step that applies one measure (such as a cut or a drill) with a workshop machine's capability at the given position on the stock.", "Fügt einen Prozessschritt hinzu, der eine Maßnahme (etwa einen Schnitt oder eine Bohrung) mit der Fähigkeit einer Werkstattmaschine an der angegebenen Position des Rohteils ausführt."))
            .action_describe("setStock", LocalizedLabel::native("Swaps the stock (the raw part, such as a box or cylinder) for one of the given kind and resets the whole process: every step and the timeline cursor are cleared.", "Tauscht das Rohteil (etwa Quader oder Zylinder) gegen eines der angegebenen Art und setzt den gesamten Prozess zurück: alle Schritte und der Zeitleisten-Cursor werden gelöscht."))
            .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole process document (stock, workshop and steps) with one of the plugin's bundled examples, by example id.", "Ersetzt das gesamte Prozessdokument (Rohteil, Werkstatt und Schritte) durch eines der mitgelieferten Beispiele, anhand der Beispiel-Id."))
            .action_describe("removeSelectedStep", LocalizedLabel::native("Removes the process step currently selected in the 3D view; nothing happens without a selection.", "Entfernt den aktuell in der 3D-Ansicht ausgewählten Prozessschritt; ohne Auswahl geschieht nichts."))
            .action_describe("exportModel", LocalizedLabel::native("Writes the processed model in the chosen format to a downloaded file on the user's machine.", "Schreibt das bearbeitete Modell im gewählten Format in eine heruntergeladene Datei auf dem Rechner des Nutzers."))
            .action_destructive("loadModelRequest")
            .action_describe("loadModelRequest", LocalizedLabel::native("Opens the host's file picker for a STEP, OBJ, STL or GLB model; the chosen file is then imported as the new stock.", "Öffnet die Dateiauswahl des Hosts für ein STEP-, OBJ-, STL- oder GLB-Modell; die gewählte Datei wird dann als neues Rohteil importiert."))
            .action_describe("setSnapshot", LocalizedLabel::native("Replaces the whole process document with the supplied document; nothing of the previous stock, workshop or steps is kept.", "Ersetzt das gesamte Prozessdokument durch das übergebene; von Rohteil, Werkstatt und Schritten bleibt nichts erhalten."))
            .action_describe("addWorkshopMachine", LocalizedLabel::native("Adds a machine from the catalogue to the workshop under the given machine id, with the capabilities that catalogue entry provides.", "Fügt der Werkstatt eine Maschine aus dem Katalog unter der angegebenen Maschinen-Id hinzu, mit den Fähigkeiten dieses Katalogeintrags."))
            .action_describe("removeWorkshopMachine", LocalizedLabel::native("Removes one machine by id from the workshop.", "Entfernt eine Maschine anhand ihrer Id aus der Werkstatt."))
            .action_describe("updateWorkshopMachine", LocalizedLabel::native("Updates one workshop machine to the supplied definition, changing only its name, icon or capabilities where they differ.", "Aktualisiert eine Werkstattmaschine auf die übergebene Definition und ändert nur Name, Symbol oder Fähigkeiten, wo sie abweichen."))
            .action_describe("importModelFile", LocalizedLabel::native("Replaces the whole document with a stock read from the given model file (name and data-URL payload) and clears the process timeline.", "Ersetzt das gesamte Dokument durch ein Rohteil aus der angegebenen Modelldatei (Name und Data-URL-Inhalt) und leert die Prozesszeitleiste."))
            .action_describe("removeStep", LocalizedLabel::native("Removes one process step by id from the timeline.", "Entfernt einen Prozessschritt anhand seiner Id aus der Zeitleiste."))
            .action_describe("moveStep", LocalizedLabel::native("Moves one process step to a new position (index) in the timeline, changing the order in which it is applied.", "Verschiebt einen Prozessschritt an eine neue Position (Index) der Zeitleiste und ändert damit die Reihenfolge seiner Anwendung."))
            .action_describe("dropStep", LocalizedLabel::native("Puts one step before or after another step of the timeline (dropPosition before or after), or, when targetId names a free piece, makes that piece the input the step works on.", "Setzt einen Schritt vor oder hinter einen anderen Schritt der Zeitleiste (dropPosition before oder after) oder macht, wenn targetId ein freies Werkstück nennt, dieses zum Eingang des Schritts."))
            .action_audience("dropStep", semio_plugin::CapabilityAudience::Input)
            .action_describe("updateStep", LocalizedLabel::native("Updates one process step to the supplied definition, changing only the fields that differ.", "Aktualisiert einen Prozessschritt auf die übergebene Definition und ändert nur die abweichenden Felder."))
            .action_describe("setStepEnabled", LocalizedLabel::native("Sets one process step on or off, to exactly the value passed, so repeating it changes nothing; a disabled step stays in the timeline but is not applied to the stock.", "Schaltet einen Prozessschritt genau nach dem übergebenen Wert ein oder aus, sodass eine Wiederholung nichts ändert; ein deaktivierter Schritt bleibt in der Zeitleiste, wird aber nicht auf das Rohteil angewendet."))
            .action_describe("patchInspector", LocalizedLabel::native("Edits one inspector field of the stock, a process step or a workshop machine with a number or text value.", "Bearbeitet ein Inspektorfeld des Rohteils, eines Prozessschritts oder einer Werkstattmaschine mit einem Zahlen- oder Textwert."))
            .action_describe("setCursor", LocalizedLabel::native("Sets how many process steps the timeline cursor has applied, which the 3D view shows the stock after.", "Legt fest, wie viele Prozessschritte der Zeitleisten-Cursor angewendet hat, wonach die 3D-Ansicht das Rohteil zeigt."))
            .action_describe("stepCursor", LocalizedLabel::native("Moves the timeline cursor by the given number of steps forward or back (never below zero).", "Bewegt den Zeitleisten-Cursor um die angegebene Zahl von Schritten vor oder zurück (nie unter null)."))
            .action_describe("stepCursorBack", LocalizedLabel::native("Moves the timeline cursor one step back so the 3D view shows the stock before the last applied step.", "Bewegt den Zeitleisten-Cursor einen Schritt zurück, sodass die 3D-Ansicht das Rohteil vor dem zuletzt angewendeten Schritt zeigt."))
            .action_describe("stepCursorForward", LocalizedLabel::native("Moves the timeline cursor one step forward so the 3D view shows the stock after the next step.", "Bewegt den Zeitleisten-Cursor einen Schritt vor, sodass die 3D-Ansicht das Rohteil nach dem nächsten Schritt zeigt."))
            .action_destructive("setStock")
            .command(internal_command("addRoutedPass", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .command(internal_command("placeMember", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .command(internal_command("moveMember", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .command(internal_command("addPlungeGroove", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .command(internal_command("addDiamondWireCrosscut", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .command(internal_command("addTableRip", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .command(internal_command("addDiamondPowerCrosscut", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .command(internal_command("addNailGunContact", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .action_with(internal_action("armNailGunContact", LocalizedLabel::native("Configure capability", "Fähigkeit konfigurieren"), ActionKind::View))
            .command(internal_command("addScrewGunDrive", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .action_with(internal_action("armScrewGunDrive", LocalizedLabel::native("Configure capability", "Fähigkeit konfigurieren"), ActionKind::View))
            .command(internal_command("addHollowChiselMortise", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .action_with(internal_action("armHollowChiselMortise", LocalizedLabel::native("Configure capability", "Fähigkeit konfigurieren"), ActionKind::View))
            .command(internal_command("addPillarCounterbore", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .action_with(internal_action("armPillarCounterbore", LocalizedLabel::native("Configure capability", "Fähigkeit konfigurieren"), ActionKind::View))
            .command(internal_command("addAngleGrinderParting", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .command(internal_command("addFloorSawCrosscut", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .command(internal_command("addCuringCompoundSpray", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .action_with(internal_action("armAngleGrinderParting", LocalizedLabel::native("Configure capability", "Fähigkeit konfigurieren"), ActionKind::View))
            .action_with(internal_action("armFloorSawCrosscut", LocalizedLabel::native("Configure capability", "Fähigkeit konfigurieren"), ActionKind::View))
            .action_with(internal_action("armCuringCompoundSpray", LocalizedLabel::native("Configure capability", "Fähigkeit konfigurieren"), ActionKind::View))
            .action_with(internal_action("armDiamondPowerCrosscut", LocalizedLabel::native("Configure capability", "Fähigkeit konfigurieren"), ActionKind::View))
            .command(internal_command("addWallSawPanel", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .command(internal_command("addPalletizeLayer", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .action_with(internal_action("armPalletizeLayer", LocalizedLabel::native("Configure capability", "Fähigkeit konfigurieren"), ActionKind::View))
            .action_with(internal_action("armWallSawPanel", LocalizedLabel::native("Configure capability", "Fähigkeit konfigurieren"), ActionKind::View))
            .command(internal_command("addOrbitalSand", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .action_with(internal_action("armOrbitalSand", LocalizedLabel::native("Configure capability", "Fähigkeit konfigurieren"), ActionKind::View))
            .command(internal_command("addSlidingMiter", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .command(internal_command("addRotaryHammerAnchorBore", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .action_with(internal_action("armRotaryHammerAnchorBore", LocalizedLabel::native("Configure capability", "Fähigkeit konfigurieren"), ActionKind::View))
            .command(internal_command("addCncRouterSlotRoute", LocalizedLabel::native("Apply capability", "Fähigkeit anwenden"), "document", ActionKind::Mutation))
            .action_with(internal_action("armCncRouterSlotRoute", LocalizedLabel::native("Configure capability", "Fähigkeit konfigurieren"), ActionKind::View))
            .action_describe("addRoutedPass", LocalizedLabel::native("Adds a routed pass along a straight path on the stock top. Needs a workshop machine id and capability id, the reference position and the start and end points in the horizontal plane.", "Fügt eine Fräsbahn entlang einer geraden Strecke auf der Rohteiloberseite hinzu. Benötigt die Ids von Werkstattmaschine und Fähigkeit, die Bezugsposition sowie Start- und Endpunkt in der Horizontalebene."))
            .command_args("addRoutedPass", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::vector("start", LocalizedLabel::native("Start point", "Startpunkt"), 2).required().hidden(), ActionArgDef::vector("end", LocalizedLabel::native("End point", "Endpunkt"), 2).required().hidden()])
            .action_describe("addPlungeGroove", LocalizedLabel::native("Adds a stopped plunge-cut groove with a circular saw on the selected timber piece (or the latest one). Needs a workshop machine id, a plunge-groove capability id and the two world points where the groove starts and ends.", "Fügt mit der Kreissäge eine abgesetzte Tauchschnittnut in das ausgewählte (sonst das neueste) Holzteil ein. Benötigt die Maschinen-Id, eine Tauchnut-Fähigkeit und die beiden Weltpunkte für Anfang und Ende der Nut."))
            .command_args("addPlungeGroove", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("start", LocalizedLabel::native("Start point", "Startpunkt"), 3).required().hidden(), ActionArgDef::vector("end", LocalizedLabel::native("End point", "Endpunkt"), 3).required().hidden()])
            .action_describe("addDiamondWireCrosscut", LocalizedLabel::native("Adds a diamond wire crosscut through the selected piece at the given world position. Needs a workshop machine id and a diamond-wire capability id.", "Fügt an der angegebenen Weltposition einen Diamantseil-Querschnitt durch das ausgewählte Teil hinzu. Benötigt die Maschinen-Id und eine Diamantseil-Fähigkeit."))
            .command_args("addDiamondWireCrosscut", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden()])
            .action_describe("addTableRip", LocalizedLabel::native("Adds a table saw rip cut through the selected piece at the given world position. Needs a workshop machine id and a table-rip capability id.", "Fügt an der angegebenen Weltposition einen Längsschnitt mit der Tischkreissäge durch das ausgewählte Teil hinzu. Benötigt die Maschinen-Id und eine Längsschnitt-Fähigkeit."))
            .command_args("addTableRip", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden()])
            .action_describe("addSlidingMiter", LocalizedLabel::native("Adds a sliding miter saw cut to the selected piece. Needs a workshop machine id, a miter capability id, the world position of the cut and the miter angle.", "Fügt dem ausgewählten Teil einen Schnitt mit der Zugsäge hinzu. Benötigt die Maschinen-Id, eine Gehrungs-Fähigkeit, die Weltposition des Schnitts und den Gehrungswinkel."))
            .command_args("addSlidingMiter", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::number("angle", LocalizedLabel::native("Miter angle", "Gehrungswinkel")).required().hidden()])
            .action_describe("addOrbitalSand", LocalizedLabel::native("Adds a process step that sands a timber surface with an orbital sander while two suction cups hold it. Needs exactly one selected piece, a workshop machine id and capability id, the position in world coordinates and the assumed vacuum holding values (cups, radius, pressure difference, friction, loads, safety factor).", "Fügt einen Prozessschritt hinzu, der eine Holzfläche mit dem Exzenterschleifer schleift, während zwei Saugnäpfe sie halten. Benötigt genau ein ausgewähltes Teil, die Id einer Werkstattmaschine und die Fähigkeits-Id, die Position in Weltkoordinaten und die angenommenen Vakuumspannwerte (Saugnäpfe, Radius, Druckdifferenz, Reibung, Lasten, Sicherheit)."))
            .command_args("addOrbitalSand", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::vector("cup0", LocalizedLabel::native("First suction cup", "Erster Saugnapf"), 2).required().hidden(), ActionArgDef::vector("cup1", LocalizedLabel::native("Second suction cup", "Zweiter Saugnapf"), 2).required().hidden(), ActionArgDef::number("cupRadius", LocalizedLabel::native("Cup radius", "Saugnapfradius")).required().hidden(), ActionArgDef::number("pressureDelta", LocalizedLabel::native("Pressure difference", "Druckdifferenz")).required().hidden(), ActionArgDef::number("friction", LocalizedLabel::native("Friction coefficient", "Reibbeiwert")).required().hidden(), ActionArgDef::number("lateralLoad", LocalizedLabel::native("Lateral load", "Seitenlast")).required().hidden(), ActionArgDef::number("upwardLoad", LocalizedLabel::native("Upward load", "Abhebende Last")).required().hidden(), ActionArgDef::number("safetyFactor", LocalizedLabel::native("Safety factor", "Sicherheitsfaktor")).required().hidden()])
            .action_describe("addWallSawPanel", LocalizedLabel::native("Adds a process step that saws a panel out of a concrete element with a rail-guided wall saw. Needs exactly one selected piece, a workshop machine id and capability id, the position in world coordinates, the feed direction, rail position, anchors and the bounds of both supports.", "Fügt einen Prozessschritt hinzu, der mit einer schienengeführten Wandsäge ein Feld aus einem Betonbauteil sägt. Benötigt genau ein ausgewähltes Teil, die Id einer Werkstattmaschine und die Fähigkeits-Id, die Position in Weltkoordinaten, Vorschubrichtung, Schienenlage, Anker und die Grenzen beider Auflagen."))
            .command_args("addWallSawPanel", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::vector("feed", LocalizedLabel::native("Feed direction", "Vorschubrichtung"), 2).required().hidden(), ActionArgDef::vector("rail", LocalizedLabel::native("Rail position", "Schienenposition"), 2).required().hidden(), ActionArgDef::vector("anchors", LocalizedLabel::native("Rail anchors", "Schienenanker"), 2).required().hidden(), ActionArgDef::vector("leftSupportMin", LocalizedLabel::native("Left support minimum", "Linke Auflage Minimum"), 3).required().hidden(), ActionArgDef::vector("leftSupportMax", LocalizedLabel::native("Left support maximum", "Linke Auflage Maximum"), 3).required().hidden(), ActionArgDef::vector("rightSupportMin", LocalizedLabel::native("Right support minimum", "Rechte Auflage Minimum"), 3).required().hidden(), ActionArgDef::vector("rightSupportMax", LocalizedLabel::native("Right support maximum", "Rechte Auflage Maximum"), 3).required().hidden()])
            .action_describe("addAngleGrinderParting", LocalizedLabel::native("Adds a process step that parts the piece with an angle grinder. Needs exactly one selected piece, a workshop machine id and capability id, the position in world coordinates and the confirmation that the piece is clamped.", "Fügt einen Prozessschritt hinzu, der das Teil mit dem Winkelschleifer trennt. Benötigt genau ein ausgewähltes Teil, die Id einer Werkstattmaschine und die Fähigkeits-Id, die Position in Weltkoordinaten und die Bestätigung, dass das Teil gespannt ist."))
            .command_args("addAngleGrinderParting", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::toggle("clampConfirmed", LocalizedLabel::native("Clamping confirmed", "Spannung bestätigt")).required().hidden()])
            .action_describe("addCuringCompoundSpray", LocalizedLabel::native("Adds a process step that sprays curing compound onto a fresh concrete surface. Needs exactly one selected piece, a workshop machine id and capability id, the position in world coordinates and the observation that the surface is ready.", "Fügt einen Prozessschritt hinzu, der Nachbehandlungsmittel auf eine Frischbetonfläche sprüht. Benötigt genau ein ausgewähltes Teil, die Id einer Werkstattmaschine und die Fähigkeits-Id, die Position in Weltkoordinaten und die Beobachtung, dass die Oberfläche bereit ist."))
            .command_args("addCuringCompoundSpray", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::toggle("surfaceReady", LocalizedLabel::native("Surface ready", "Oberfläche bereit")).required().hidden()])
            .action_describe("addPillarCounterbore", LocalizedLabel::native("Adds a process step that drills a counterbore with a pillar drill. Needs exactly one selected piece, a workshop machine id and capability id, the position in world coordinates and the bounds of the drill table and clamp.", "Fügt einen Prozessschritt hinzu, der mit der Säulenbohrmaschine eine Senkbohrung bohrt. Benötigt genau ein ausgewähltes Teil, die Id einer Werkstattmaschine und die Fähigkeits-Id, die Position in Weltkoordinaten und die Grenzen von Bohrtisch und Spanner."))
            .command_args("addPillarCounterbore", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::vector("tableMin", LocalizedLabel::native("Table minimum", "Tisch Minimum"), 3).required().hidden(), ActionArgDef::vector("tableMax", LocalizedLabel::native("Table maximum", "Tisch Maximum"), 3).required().hidden(), ActionArgDef::vector("clampMin", LocalizedLabel::native("Clamp minimum", "Spanner Minimum"), 3).required().hidden(), ActionArgDef::vector("clampMax", LocalizedLabel::native("Clamp maximum", "Spanner Maximum"), 3).required().hidden()])
            .action_describe("addScrewGunDrive", LocalizedLabel::native("Adds a process step that drives a screw with a screw gun. Needs exactly one selected piece, a workshop machine id and capability id, the position in world coordinates and the bounds of table and clamp.", "Fügt einen Prozessschritt hinzu, der mit dem Schrauber eine Schraube eindreht. Benötigt genau ein ausgewähltes Teil, die Id einer Werkstattmaschine und die Fähigkeits-Id, die Position in Weltkoordinaten und die Grenzen von Tisch und Spanner."))
            .command_args("addScrewGunDrive", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::vector("tableMin", LocalizedLabel::native("Table minimum", "Tisch Minimum"), 3).required().hidden(), ActionArgDef::vector("tableMax", LocalizedLabel::native("Table maximum", "Tisch Maximum"), 3).required().hidden(), ActionArgDef::vector("clampMin", LocalizedLabel::native("Clamp minimum", "Spanner Minimum"), 3).required().hidden(), ActionArgDef::vector("clampMax", LocalizedLabel::native("Clamp maximum", "Spanner Maximum"), 3).required().hidden()])
            .action_describe("addHollowChiselMortise", LocalizedLabel::native("Adds a process step that cuts a square mortise with a hollow chisel. Needs exactly one selected piece, a workshop machine id and capability id, the position in world coordinates and the bounds of table, fence and clamp.", "Fügt einen Prozessschritt hinzu, der mit dem Hohlmeißel ein rechteckiges Zapfenloch stemmt. Benötigt genau ein ausgewähltes Teil, die Id einer Werkstattmaschine und die Fähigkeits-Id, die Position in Weltkoordinaten und die Grenzen von Tisch, Anschlag und Spanner."))
            .command_args("addHollowChiselMortise", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::vector("tableMin", LocalizedLabel::native("Table minimum", "Tisch Minimum"), 3).required().hidden(), ActionArgDef::vector("tableMax", LocalizedLabel::native("Table maximum", "Tisch Maximum"), 3).required().hidden(), ActionArgDef::vector("fenceMin", LocalizedLabel::native("Fence minimum", "Anschlag Minimum"), 3).required().hidden(), ActionArgDef::vector("fenceMax", LocalizedLabel::native("Fence maximum", "Anschlag Maximum"), 3).required().hidden(), ActionArgDef::vector("clampMin", LocalizedLabel::native("Clamp minimum", "Spanner Minimum"), 3).required().hidden(), ActionArgDef::vector("clampMax", LocalizedLabel::native("Clamp maximum", "Spanner Maximum"), 3).required().hidden()])
            .action_describe("addCncRouterSlotRoute", LocalizedLabel::native("Adds a process step that routes a slot on a CNC router while three suction cups hold the piece. Needs exactly one selected piece, a workshop machine id and capability id, the position in world coordinates, the machine bed bounds, the three cup positions and the vacuum confirmation.", "Fügt einen Prozessschritt hinzu, der auf der CNC-Fräse eine Nut fräst, während drei Saugnäpfe das Teil halten. Benötigt genau ein ausgewähltes Teil, die Id einer Werkstattmaschine und die Fähigkeits-Id, die Position in Weltkoordinaten, die Grenzen des Maschinentischs, die drei Saugnapfpositionen und die Vakuumbestätigung."))
            .command_args("addCncRouterSlotRoute", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::vector("bedMin", LocalizedLabel::native("Bed minimum", "Maschinentisch Minimum"), 3).required().hidden(), ActionArgDef::vector("bedMax", LocalizedLabel::native("Bed maximum", "Maschinentisch Maximum"), 3).required().hidden(), ActionArgDef::vector("cupOne", LocalizedLabel::native("First suction cup", "Erster Saugnapf"), 2).required().hidden(), ActionArgDef::vector("cupTwo", LocalizedLabel::native("Second suction cup", "Zweiter Saugnapf"), 2).required().hidden(), ActionArgDef::vector("cupThree", LocalizedLabel::native("Third suction cup", "Dritter Saugnapf"), 2).required().hidden(), ActionArgDef::toggle("vacuumConfirmed", LocalizedLabel::native("Vacuum confirmed", "Vakuum bestätigt")).required().hidden()])
            .action_describe("addRotaryHammerAnchorBore", LocalizedLabel::native("Adds a process step that drills an anchor hole into concrete with a rotary hammer. Needs exactly one selected piece, a workshop machine id and capability id, the position in world coordinates, the bounds of table and clamp and the dust extraction confirmation.", "Fügt einen Prozessschritt hinzu, der mit dem Bohrhammer ein Ankerloch in Beton bohrt. Benötigt genau ein ausgewähltes Teil, die Id einer Werkstattmaschine und die Fähigkeits-Id, die Position in Weltkoordinaten, die Grenzen von Tisch und Spanner und die Bestätigung der Staubabsaugung."))
            .command_args("addRotaryHammerAnchorBore", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::vector("tableMin", LocalizedLabel::native("Table minimum", "Tisch Minimum"), 3).required().hidden(), ActionArgDef::vector("tableMax", LocalizedLabel::native("Table maximum", "Tisch Maximum"), 3).required().hidden(), ActionArgDef::vector("clampMin", LocalizedLabel::native("Clamp minimum", "Spanner Minimum"), 3).required().hidden(), ActionArgDef::vector("clampMax", LocalizedLabel::native("Clamp maximum", "Spanner Maximum"), 3).required().hidden(), ActionArgDef::toggle("dustExtractionConfirmed", LocalizedLabel::native("Dust extraction confirmed", "Absaugung bestätigt")).required().hidden()])
            .action_describe("addFloorSawCrosscut", LocalizedLabel::native("Adds a process step that crosscuts a slab with a floor saw. Needs exactly one selected piece, a workshop machine id and capability id, the position in world coordinates and the plan bounds of the two supports.", "Fügt einen Prozessschritt hinzu, der eine Platte mit dem Fugenschneider quer schneidet. Benötigt genau ein ausgewähltes Teil, die Id einer Werkstattmaschine und die Fähigkeits-Id, die Position in Weltkoordinaten und die Grundrissgrenzen der beiden Auflagen."))
            .command_args("addFloorSawCrosscut", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::vector("support0Min", LocalizedLabel::native("First support minimum", "Erste Auflage Minimum"), 2).required().hidden(), ActionArgDef::vector("support0Max", LocalizedLabel::native("First support maximum", "Erste Auflage Maximum"), 2).required().hidden(), ActionArgDef::vector("support1Min", LocalizedLabel::native("Second support minimum", "Zweite Auflage Minimum"), 2).required().hidden(), ActionArgDef::vector("support1Max", LocalizedLabel::native("Second support maximum", "Zweite Auflage Maximum"), 2).required().hidden()])
            .action_describe("addDiamondPowerCrosscut", LocalizedLabel::native("Adds a process step that crosscuts the piece with a diamond power cutter. Needs exactly one selected piece, a workshop machine id and capability id, the position in world coordinates and the bounds of the two supports.", "Fügt einen Prozessschritt hinzu, der das Teil mit dem Diamant-Trennschneider quer trennt. Benötigt genau ein ausgewähltes Teil, die Id einer Werkstattmaschine und die Fähigkeits-Id, die Position in Weltkoordinaten und die Grenzen der beiden Auflagen."))
            .command_args("addDiamondPowerCrosscut", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::vector("support0Min", LocalizedLabel::native("First support minimum", "Erste Auflage Minimum"), 3).required().hidden(), ActionArgDef::vector("support0Max", LocalizedLabel::native("First support maximum", "Erste Auflage Maximum"), 3).required().hidden(), ActionArgDef::vector("support1Min", LocalizedLabel::native("Second support minimum", "Zweite Auflage Minimum"), 3).required().hidden(), ActionArgDef::vector("support1Max", LocalizedLabel::native("Second support maximum", "Zweite Auflage Maximum"), 3).required().hidden()])
            .action_describe("addNailGunContact", LocalizedLabel::native("Adds a process step that drives a nail through the piece into a backing piece with a contact nail gun. Needs exactly one selected piece, a workshop machine id and capability id, the position in world coordinates, the backing piece, the bounds of table and clamp and both trigger witnesses (nose depressed, trigger pulled).", "Fügt einen Prozessschritt hinzu, der mit dem Kontaktnagler einen Nagel durch das Teil in ein Unterlageteil treibt. Benötigt genau ein ausgewähltes Teil, die Id einer Werkstattmaschine und die Fähigkeits-Id, die Position in Weltkoordinaten, das Unterlageteil, die Grenzen von Tisch und Spanner sowie beide Auslösezeugen (Nase eingedrückt, Abzug betätigt)."))
            .command_args("addNailGunContact", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::text("backingInput", LocalizedLabel::native("Backing piece", "Unterlageteil")).required().hidden(), ActionArgDef::vector("tableMin", LocalizedLabel::native("Table minimum", "Tisch Minimum"), 3).required().hidden(), ActionArgDef::vector("tableMax", LocalizedLabel::native("Table maximum", "Tisch Maximum"), 3).required().hidden(), ActionArgDef::vector("clampMin", LocalizedLabel::native("Clamp minimum", "Spanner Minimum"), 3).required().hidden(), ActionArgDef::vector("clampMax", LocalizedLabel::native("Clamp maximum", "Spanner Maximum"), 3).required().hidden(), ActionArgDef::toggle("contactDepressed", LocalizedLabel::native("Contact nose depressed", "Kontaktnase eingedrückt")).required().hidden(), ActionArgDef::toggle("triggerIntent", LocalizedLabel::native("Trigger pulled", "Auslöser betätigt")).required().hidden()])
            .action_describe("addPalletizeLayer", LocalizedLabel::native("Adds a robot palletizing step that moves a layer from the pickup bed to a pallet. Needs exactly one selected piece, a workshop machine id and capability id, the position, the workcell origin, payload mass, lift height and the ids of pickup bed and destination pallet.", "Fügt einen Roboter-Palettierschritt hinzu, der eine Lage vom Aufnahmetisch auf eine Palette umsetzt. Benötigt genau ein ausgewähltes Teil, die Id einer Werkstattmaschine und die Fähigkeits-Id, die Position, den Zellenursprung, Traglast, Hubhöhe sowie die Ids von Aufnahmetisch und Zielpalette."))
            .command_args("addPalletizeLayer", vec![ActionArgDef::text("machineId", LocalizedLabel::native("Machine", "Maschine")).required().hidden(), ActionArgDef::text("capabilityId", LocalizedLabel::native("Capability", "Fähigkeit")).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::vector("workcellOrigin", LocalizedLabel::native("Workcell origin", "Zellenursprung"), 3).required().hidden(), ActionArgDef::number("payloadMass", LocalizedLabel::native("Payload mass", "Traglast")).required().hidden(), ActionArgDef::number("liftZ", LocalizedLabel::native("Lift height", "Hubhöhe")).required().hidden(), ActionArgDef::text("pickupBed", LocalizedLabel::native("Pickup bed", "Aufnahmetisch")).required().hidden(), ActionArgDef::text("destinationPallet", LocalizedLabel::native("Destination pallet", "Zielpalette")).required().hidden()])
            .action_describe("placeMember", LocalizedLabel::native("Places a new rectangular blank of the given material as an independent piece of the process. Needs width, depth and height, the position and the material; no existing piece is changed.", "Setzt ein neues rechteckiges Rohteil aus dem gewählten Material als eigenständiges Teil in den Prozess. Benötigt Breite, Tiefe und Höhe, die Position und das Material; vorhandene Teile bleiben unverändert."))
            .command_args("placeMember", vec![ActionArgDef::vector("dimensions", LocalizedLabel::native("Dimensions", "Abmessungen"), 3).required().hidden(), ActionArgDef::vector("position", LocalizedLabel::native("Position", "Position"), 3).required().hidden(), ActionArgDef::select("material", LocalizedLabel::native("Material", "Material"), [("concrete", "Concrete", "Beton"), ("freshConcrete", "Fresh concrete", "Frischbeton"), ("mildSteel", "Mild steel", "Baustahl"), ("timber", "Timber", "Holz")].map(|(id, en, de)| ActionArgOption::new(id, LocalizedLabel::native(en, de))).to_vec()).required().hidden()])
            .action_describe("moveMember", LocalizedLabel::native("Moves the one selected piece by the given offset along the world axes, as a new process step. Needs exactly one selected piece and a non-zero offset.", "Verschiebt das eine ausgewählte Teil als neuen Prozessschritt um den angegebenen Versatz entlang der Weltachsen. Benötigt genau ein ausgewähltes Teil und einen Versatz ungleich null."))
            .command_args("moveMember", vec![ActionArgDef::vector("offset", LocalizedLabel::native("Offset", "Versatz"), 3).required().hidden()])
            .action_destructive("importModelFile"))
            .interactive_jobs(InteractiveJobClassification::Migrated)
            .build_definition()
}
//#endregion 🔖️Manifest

//#region 🔧️Behavior

/// 🔌️ Refreshes contributed `process.machines` catalogs when the host pushes a new catalogue.

//#endregion 🔧️Behavior

//#region 🔖️Io
/// 🔌️ This app's typed media I/O surface (`AppDefinition.io`) — mirrors `crate::
/// artifact_kind()`'s literal for `"3d.process"` (schema/media type/export+import formats/presentation
/// fields copied verbatim), plus the two workflow ports: `geometry:in` (Many, unrequired — accepts
/// upstream geometry producers, e.g. cad/lowpoly) and `brep:out` (Many, unrequired, `kind_id:
/// "3d.process"` — reusing the artifact kind already declared, never a second `.artifact_kind(...)` call).
pub fn process3d_io() -> semio_plugin::AppIo {
    semio_plugin::AppIo {
        artifact_schema: semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA.into(),
        artifact_media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Brep },
        ports: vec![
            semio_plugin::MediaPortSpec {
                id: "geometry:in".into(),
                label: LocalizedLabel::native("Geometry", "Geometrie"),
                direction: semio_plugin::MediaPortDirection::In,
                media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Any },
                kind_id: None,
                required: false,
                multiplicity: semio_plugin::PortMultiplicity::Many,
            },
            semio_plugin::MediaPortSpec {
                id: "brep:out".into(),
                label: LocalizedLabel::native("Brep", "B-Rep"),
                direction: semio_plugin::MediaPortDirection::Out,
                media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Brep },
                kind_id: Some("3d.process".into()),
                required: false,
                multiplicity: semio_plugin::PortMultiplicity::Many,
            },
        ],
        export_formats: vec![],
        import_formats: vec![],
        artifact: semio_plugin::ArtifactPresentation { id: "3d.process".into(), name: "3D Process".into(), dimension: "3d".into(), component_kind: "process3d".into() },
    }
}
//#endregion 🔖️Io

