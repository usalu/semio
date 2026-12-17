//! 🕹️ Process 3d play app core — the `ArtifactEditor` impl (dispatch-only), the aggregated command enum,
//! the retained command jobs, the placement hover transient and the typed media I/O surface.
//!
//! The manifest stitch stays in the editor crate, which re-exports this crate; the initialization declarations live here because the birth impl for the play app must be local to its crate.
#![cfg_attr(test, recursion_limit = "512")]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_process_process3d_commands::{camera, contribution, cursor, document, engagement, inspector, media, pieces, step, stock, sun, workshop, world};
use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation, PROCESS3D_DEFAULT_UTILITY, Process3dConfigSetCamera, Process3dConfigSetIsolated, Process3dConfigSetContributions, Process3dConfigSetCursor, Process3dConfigSetEngagementInput, Process3dConfigSetSun, Process3dConfigSetUtilityRequest};
use semio_s_artifact_process_process3d_modes as edit;
use semio_s_artifact_process_process3d_modes::windows::workpiece;
use semio_s_artifact_process_process3d_panels::{catalogue, document as document_panel, inspection, workshop as workshop_panel};
use semio_s_artifact_process_process3d_presence::{Process3dPresence, Process3dPresenceMutation};
use semio_s_artifact_process_process3d_kit::{editor::process3d::terminology::process3d_labels, internal_action, internal_command, process3d_action_fault, process3d_interaction_definition, installable_contributions, reset_process3d_document_effect, PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES, PROCESS3D_CONFIG_CONTRIBUTIONS_UNIT_BYTES, PROCESS3D_EXAMPLE_CONCRETE_FOREST, PROCESS3D_EXAMPLE_PLATE, PROCESS3D_EXAMPLE_DEMO, PROCESS3D_INTERACTION_DOMAIN};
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
#[path = "../🫧️transient/👆️placement/🦀️.rs"]
pub mod placement_hover;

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
pub use retained_commands::*;

pub use process3d_edit_store as store_preparation;
pub use store_preparation::*;

//#region 🧾️ProofCatalogs
struct Process3dBoundedProofs;
impl Process3dBoundedProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Process3dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play/🦀️.rs",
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
            "addPlungeGroove" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addDiamondWireCrosscut" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addTableRip" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addDiamondPowerCrosscut" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addNailGunContact" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "armNailGunContact" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addScrewGunDrive" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "armScrewGunDrive" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addRotaryHammerAnchorBore" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "armRotaryHammerAnchorBore" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addCncRouterSlotRoute" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "armCncRouterSlotRoute" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addHollowChiselMortise" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "armHollowChiselMortise" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addPillarCounterbore" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "armPillarCounterbore" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addAngleGrinderParting" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "armAngleGrinderParting" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "armDiamondPowerCrosscut" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addWallSawPanel" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addPalletizeLayer" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "armPalletizeLayer" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "armWallSawPanel" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addOrbitalSand" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "armOrbitalSand" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addFloorSawCrosscut" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "armFloorSawCrosscut" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addCuringCompoundSpray" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "armCuringCompoundSpray" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addSlidingMiter" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "addRoutedPass" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "placeMember" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "moveMember" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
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
            "exportModel" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "setCursor" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "stepCursor" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "stepCursorBack" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "stepCursorForward" => ToolExecutionContract::bounded_first_step(8_192, 64, 1, 16_384, 7_500),
            "selectPiece" => process3d_bounded_contract(),
            "isolatePiece" => process3d_bounded_contract(),
            "showAllPieces" => process3d_bounded_contract(),
            "renameStep" => process3d_bounded_contract(),
            "showStateAfterStep" => process3d_bounded_contract(),
            "deleteBranch" => process3d_bounded_contract(),
        }
    }
}

struct Process3dModelImportProofs;
impl Process3dModelImportProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Process3dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play/🦀️.rs",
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
        owner_file: "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play/🦀️.rs",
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
#[path = "../🌱️initialization/🦀️.rs"]
mod initialization;
pub use initialization::{Process3dConfigGenesis, Process3dInstanceDeclarations, Process3dNativeRegistration};
pub use editor_impl::*;

//#endregion 🔖️Process3dPlayApp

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
