use crate::context;


use super::*;
use semio_plugin::create_default_layout;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionDescriptor;
use semio_plugin::AppDefinition;
use semio_plugin::AppIo;
use semio_plugin::AppOperationContext;
use semio_plugin::AppRenderOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigSpec;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::InteractionRef;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Media;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::PluginAssemblyError;
use semio_plugin::UtilityCategory;
use semio_plugin::UtilityDefinition;
use semio_plugin::ViewModel;
use semio_plugin::WindowMeasure;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::EphemeralEmit;
use std::collections::HashMap;
use semio_framework_2d_compute::EngineHandles;

//#region 🧪️RetainedCommandEnvelope
#[test]
fn fem3d_window_config_retained_command_fixture_matches_exact_routes_and_value_codec_boundaries() {
    let fixture: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(include_str!("../🧫️fixtures/🚧️retained-command-limits/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("language-neutral retained fixture");
    let migrated: Vec<&str> = fixture["routes"].as_array().expect("routes").iter().filter(|row| row["disposition"].as_str() == Some("Migrated")).map(|row| row["id"].as_str().expect("route id")).collect();
    assert_eq!(migrated, FEM3D_RETAINED_TOOL_IDS);
    assert_eq!(FEM3D_RETAINED_PUBLICATION_CONTRACTS.len(), migrated.len());
    for (row, contract) in fixture["routes"].as_array().expect("routes").iter().zip(FEM3D_RETAINED_PUBLICATION_CONTRACTS) {
        assert_eq!(row["id"].as_str(), Some(contract.tool_id));
        let declared: Vec<&str> = row["lanes"].as_array().expect("lanes").iter().map(|lane| lane.as_str().expect("lane id")).collect();
        let actual: Vec<&str> = contract
            .lanes
            .iter()
            .map(|lane| match lane {
                ArtifactToolPublicationLane::Artifact => "Artifact",
                ArtifactToolPublicationLane::Config => "Config",
                ArtifactToolPublicationLane::Draft => "Draft",
                ArtifactToolPublicationLane::Presence => "Presence",
                ArtifactToolPublicationLane::Transient => "Transient",
                ArtifactToolPublicationLane::WindowConfig => "WindowConfig",
                ArtifactToolPublicationLane::WindowTransient => "WindowTransient",
                ArtifactToolPublicationLane::Child => "Child",
                ArtifactToolPublicationLane::HostOnly => "HostOnly",
                ArtifactToolPublicationLane::Interaction => "Interaction",
                ArtifactToolPublicationLane::EphemeralWrite => "EphemeralWrite",
            })
            .collect();
        assert_eq!(declared, actual, "publication lanes drifted for {}", contract.tool_id);
    }
    assert_eq!(fixture["limits"]["rawBytes"].as_u64(), Some(FEM3D_RETAINED_RAW_BYTES as u64));
    assert_eq!(fixture["limits"]["commandStepBytes"].as_u64(), Some(FEM3D_RETAINED_OUTPUT_BYTES as u64));
    assert_eq!(fixture["limits"]["workItems"].as_u64(), Some(FEM3D_RETAINED_WORK_ITEMS as u64));
    assert_eq!(fixture["limits"]["decodedItems"].as_u64(), Some(FEM3D_RETAINED_DECODED_ITEMS as u64));
    assert_eq!(fixture["limits"]["artifactStoreBytes"].as_u64(), Some(FEM3D_ARTIFACT_STORE_MAXIMUM_BYTES as u64));
    assert_eq!(fixture["limits"]["windowCommandValueBytes"].as_u64(), Some(FEM3D_WINDOW_COMMAND_VALUE_BYTES as u64));

}


/// ⚖️ LAW: every one of the 34 declared actions is owned by `Fem3dRetainedCommandJobFactory`, is
/// classified `Migrated` in the manifest, and declares a nonempty publication lane contract.
/// `AppActionRegistry::tool_job_registration` enforces the same set equality at app construction
/// (`interactive-job.catalog-incomplete`), and `validate_ui_dispatch_classification` rejects anything
/// not `Migrated` at the very first gate of `handle_action` — this pins both, so a future row that
/// forgets its retained-tool-id, its classification or its lane contract fails here instead of going
/// silently dispatch-dead the way 16 of these 18 rows were.
#[semio_framework_async_macros::async_test]
async fn retained_route_dispositions_are_exact_and_exhaustive() {
    use semio_framework::ToolExecutionShape;
    assert_eq!(<Fem3dPlayApp as ArtifactEditor>::bounded_first_step_tool_proofs().len(), FEM3D_RETAINED_TOOL_IDS.len());
    assert_eq!(FEM3D_RETAINED_PUBLICATION_CONTRACTS.len(), FEM3D_RETAINED_TOOL_IDS.len());
    assert_eq!(fem3d_retained_contract().shape, ToolExecutionShape::BoundedFirstStep);
    assert_eq!(ToolJobFactory::execution_contract(&Fem3dRetainedCommandJobFactory::new("s.fem.fem3d@1/*#editor")), fem3d_retained_contract());
    let mut sorted_ids = FEM3D_RETAINED_TOOL_IDS.to_vec();
    sorted_ids.sort_unstable();
    sorted_ids.dedup();
    assert_eq!(sorted_ids.len(), FEM3D_RETAINED_TOOL_IDS.len(), "duplicate retained tool ids in {FEM3D_RETAINED_TOOL_IDS:?}");
    assert_eq!(Fem3dRetainedCommandJobFactory::TOOL_IDS, FEM3D_RETAINED_TOOL_IDS);
    for command in every_command() {
        let tool_id = command.command_id();
        assert!(FEM3D_RETAINED_TOOL_IDS.contains(&tool_id), "command {tool_id} is not owned by Fem3dRetainedCommandJobFactory");
        let contract = FEM3D_RETAINED_PUBLICATION_CONTRACTS.iter().find(|contract| contract.tool_id == tool_id).unwrap_or_else(|| panic!("tool {tool_id} declares a publication contract"));
        assert!(!contract.lanes.is_empty(), "tool {tool_id} declares a nonempty publication lane set");
    }
    let definition = create_fem3d_app();
    for tool_id in FEM3D_RETAINED_TOOL_IDS {
        let interactive_job = definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&definition, window)).find(|action| action.id == *tool_id).map(|action| action.semantics.execution.interactive_job).or_else(|| definition.commands.iter().find(|command| command.id == *tool_id).map(|command| command.semantics.execution.interactive_job)).unwrap_or_else(|| panic!("verb {tool_id} is declared by the manifest"));
        assert_eq!(interactive_job, InteractiveJobClassification::Migrated, "verb {tool_id} must be UI-dispatchable");
    }
}

/// 📄️ LAW: the Artifact lane every document tool publishes into has a real one-item preparation
/// factory — a tool without `build_artifact_store_one_item_preparation_factory` is rejected at
/// dispatch with `interactive-job.publication-authority-missing`. fem3d has no `Config` lane
/// (`NoConfig`), so no config preparation factory is owed.
#[semio_framework_async_macros::async_test]
async fn the_artifact_publication_lane_has_a_preparation_factory() {
    assert!(<Fem3dPlayApp as ArtifactEditor>::build_artifact_store_one_item_preparation_factory().is_some());
    assert!(!FEM3D_RETAINED_PUBLICATION_CONTRACTS.iter().any(|contract| contract.lanes.contains(&ArtifactToolPublicationLane::Config)), "no fem3d tool publishes into a config lane the app does not own");
}

/// 📚️ LAW: every document mutation the 15 Artifact-lane tools can emit fits the Artifact lane's
/// one-item envelope, measured on the boot document (the largest fixture this app ships).
#[semio_framework_async_macros::async_test]
async fn every_boot_document_mutation_is_admissible_on_the_artifact_lane() {
    let boot = crate::context::Retiring::new(semio_s_artifact_fem_3d_io::standards::v1::subsets::any::io::fem3d_boot_snapshot().expect("boot snapshot"));
    let factory = Fem3dArtifactPreparationFactory;
    for solid in &boot.solids {
        let mutation = Fem3dMutation::CreateSolid(semio_s_artifact_fem_3d_mesh_solids::standards::v1::subsets::any::schema::mutations::create_solid::CreateSolid { solid: solid.clone(), index: None });
        assert!(factory.preflight(&mutation, store::os_store::store_schema::HistoryLane::Document).is_ok(), "solid {} exceeds the artifact one-item envelope", solid.id);
    }
    for node in boot.nodes.iter() {
        let mutation = Fem3dMutation::CreateNode(semio_s_artifact_fem_3d_mesh_topology::standards::v1::subsets::any::schema::mutations::create_node::CreateNode { node: semio_s_fem_node::volumetric::FemNodeValue { id: node.id.get().clone(), x: node.x, y: node.y, z: node.z }, index: None });
        assert!(factory.preflight(&mutation, store::os_store::store_schema::HistoryLane::Document).is_ok(), "node {} exceeds the artifact one-item envelope", node.id.as_str());
    }
    assert!(factory
        .preflight(&Fem3dMutation::CreateNode(semio_s_artifact_fem_3d_mesh_topology::standards::v1::subsets::any::schema::mutations::create_node::CreateNode { node: semio_s_fem_node::volumetric::FemNodeValue { id: "n0".into(), x: 0.0, y: 0.0, z: 0.0 }, index: None }), store::os_store::store_schema::HistoryLane::Interaction)
        .is_err());
}

/// 🚀️ LAW: the editor boots with real geometry, so the `World3d` Model window has something to mesh
/// on first paint instead of the pre-fix empty document.
#[semio_framework_async_macros::async_test]
async fn initial_snapshot_is_the_bundled_example_not_empty() {
    let snapshot = crate::context::Retiring::new(<Fem3dPlayApp as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births"));
    let expected = crate::context::Retiring::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::parse_dsl(semio_s_artifact_fem_3d_io::examples::concrete_forest::PRIMARY_TEXT).expect("concrete-forest example parses"));
    assert_eq!(snapshot.nodes.len(), expected.nodes.len(), "expected the bundled concrete-forest example's nodes");
    assert_eq!(snapshot.elements.len(), expected.elements.len(), "expected the bundled concrete-forest example's elements");
}
//#endregion 🧪️RetainedCommandEnvelope

use crate::context::dispatch;

use crate::context::fem3d_app;

use crate::context::Fem3dApp;
use semio_plugin::artifact_app_laws::assert_undo_redo_round_trip;

//#region 🔖️CommandSurface
/// 🧾️ One representative value per row, in declaration (= binary ordinal) order — mirrors the exact
/// fixture values the pre-migration `fem3d_protocol` crate's own `Fem3dCommand` test used.
fn every_command() -> Vec<Fem3dCommand> {
    vec![
        Fem3dCommand::AddNode(add_node::AddNode { x: 1.0, y: 2.0, z: 3.0 }),
        Fem3dCommand::AddBar(add_bar::AddBar { start: "n1".into(), end: "n2".into(), material_id: "steel".into(), section_id: "rod".into() }),
        Fem3dCommand::AddFrame(add_frame::AddFrame { start: "n1".into(), end: "n2".into(), material_id: "steel".into(), section_id: "hea200".into(), roll: 0.5 }),
        Fem3dCommand::AddMaterial(add_material::AddMaterial { nu: None, rho: None, alpha: None, name: "Steel".into(), e: 2.1e11, g: 8.077e10 }),
        Fem3dCommand::AddSection(add_section::AddSection { name: "HEA200".into(), area: 0.00538, iy: 0.0000369, iz: 0.0000133, j: 0.0000006 }),
        Fem3dCommand::AddSupport(add_support::AddSupport { node_id: "n1".into(), fixed: semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof::ALL.to_vec() }),
        Fem3dCommand::AddNodalLoad(add_nodal_load::AddNodalLoad { node_id: "n1".into(), dof: semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof::Tz, value: -5000.0, case_id: Some("live".into()) }),
        Fem3dCommand::AddMemberUdl(add_member_udl::AddMemberUdl { element_id: "e1".into(), wx: 0.0, wy: 0.0, wz: -500.0, case_id: None }),
        Fem3dCommand::AddAreaLoad(add_area_load::AddAreaLoad { solid_id: "sol1".into(), pressure: 5000.0, case_id: Some("dead".into()) }),
        Fem3dCommand::AddSolid(add_solid::AddSolid { name: None, outline: None, holes: None, x: 0.0, y: 0.0, width: 4.0, depth: 2.0, height: 0.5, material_id: "concrete".into(), base_z: Some(0.0), layers: Some(2), mesh_size: None, axis: None }),
        Fem3dCommand::AddLoadCase(add_load_case::AddLoadCase { name: "Live".into(), self_weight: false }),
        Fem3dCommand::AddCombination(add_combination::AddCombination { name: "ULS".into(), terms: "[[\"dead\",1.35],[\"live\",1.5]]".into() }),
        Fem3dCommand::SetSelfWeight(set_self_weight::SetSelfWeight { case_id: "dead".into(), enabled: true }),
        Fem3dCommand::SetAnalysisSettings(set_analysis_settings::SetAnalysisSettings { modal_count: Some(5), buckling_count: None, deformation_scale: Some(30.0), field: None, value: None, window_id: None }),
        Fem3dCommand::RemoveSelection(remove_selection::RemoveSelection { ids: vec!["scope:1:4:node2:n1".into(), "scope:1:7:element2:e1".into()] }),
        Fem3dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: semio_s_artifact_fem_3d_io::examples::demo::ID.into() }),
        Fem3dCommand::SetCamera(set_camera::SetCamera { camera: semio_os_kernel::Viewport3dOrbit { position: [8.0, -3.0, 5.0], target: [0.0; 3], zoom: 1.25, up: None } }),
        Fem3dCommand::SetResultDisplay(set_result_display::SetResultDisplay { source_id: Some("dead".into()), mode: "modal".into(), mode_index: 0, field: None, value: None, window_id: None }),
        Fem3dCommand::PatchNode(patch_node::PatchNode { id: "n1".into(), field: "x".into(), value: "1.5".into() }),
        Fem3dCommand::PatchElement(patch_element::PatchElement { id: "e1".into(), field: "roll".into(), value: "0.1".into() }),
        Fem3dCommand::PatchMaterial(patch_material::PatchMaterial { id: "steel".into(), field: "nu".into(), value: "0.3".into() }),
        Fem3dCommand::PatchSection(patch_section::PatchSection { id: "hea200".into(), field: "area".into(), value: "0.006".into() }),
        Fem3dCommand::PatchSupport(patch_support::PatchSupport { id: "s1".into(), field: "tz".into(), value: "true".into() }),
        Fem3dCommand::PatchSolid(patch_solid::PatchSolid { id: "sol1".into(), field: "axis".into(), value: "y".into() }),
        Fem3dCommand::PatchLoad(patch_load::PatchLoad { id: "scope:1:4:load4:live2:l2".into(), field: "value".into(), value: "-1000".into() }),
        Fem3dCommand::PatchLoadCase(patch_load_case::PatchLoadCase { id: "live".into(), field: "name".into(), value: "Imposed".into() }),
        Fem3dCommand::PatchCombination(patch_combination::PatchCombination { id: "uls".into(), field: "term:live".into(), value: "1.5".into() }),
        Fem3dCommand::SetResultAnimation(set_result_animation::SetResultAnimation { phase: Some(0.5), playing: Some(true), speed: None, loop_mode: Some("pingPong".into()), waveform: None, field: None, value: None, window_id: Some("results-left".into()) }),
        Fem3dCommand::ResultAnimationTick(result_animation_tick::ResultAnimationTick { window_id: "results-left".into() }),
        Fem3dCommand::FocusEntity(focus_entity::FocusEntity { id: "scope:1:4:node2:n1".into() }),
        Fem3dCommand::TranslateSelection(translate_selection::TranslateSelection { ids: vec!["scope:1:4:node2:n1".into()], dx: 0.5, dy: 0.0, dz: -0.25, phase: Some("stream".into()), reason: None }),
        Fem3dCommand::RotateSelection(rotate_selection::RotateSelection { ids: Vec::new(), ax: 0.0, ay: 0.0, az: 1.0, angle: 0.1, phase: Some("abort".into()), reason: Some("blur".into()) }),
        Fem3dCommand::ScaleSelection(scale_selection::ScaleSelection { ids: vec!["scope:1:5:solid4:sol1".into()], sx: 2.0, sy: 1.0, sz: 1.0, phase: None, reason: None }),
        Fem3dCommand::SetTransformGumballFlag(set_transform_gumball_flag::SetTransformGumballFlag { flag: "rotate".into(), pressed: Some(false) }),
        Fem3dCommand::ExportMedia(export_media::ExportMedia { format: "xlsx".into() }),
        Fem3dCommand::LoadMediaRequest(load_media_request::LoadMediaRequest {}),
        Fem3dCommand::ImportMediaFile(import_media_file::ImportMediaFile { name: "a.csv".into(), payload: "id".into() }),
    ]
}

/// 🏷️ Every declared manifest action id must be reachable as exactly one command row, and every
/// row's wire keyword must be distinct.
#[semio_framework_async_macros::async_test]
async fn command_ids_are_unique_and_match_the_declared_manifest_actions() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(|command| command.command_id()).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    assert_eq!(ids.len(), 37, "every Fem3dCommand row must be covered by every_command()");
}

/// 📝️ LAW: text and binary are two projections of the same command, for every single row.
#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_through_text_and_binary() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}

/// 📌️ LAW: the command wire format, row for row — the hex list is positionally aligned to
/// `every_command()`. Rows 1–18 carry the values the old `📡️protocol` crate's baseline dump used
/// (ticket `26/08/05/FEM-PLUGIN-MIGRATION-TO-CRATE-AND-TAXONOMY-CONSOLIDATION`,
/// `🧪️wire-baseline-before-3d.txt`); `setActiveExample` was re-pinned when the example became `demo`
/// and `setResultDisplay` when its `field`/`value`/`window_id` triple was appended, rows 19–34 were
/// pinned at their introduction (ticket `26/09/16/FEM-3D-INTERACTIVE-FEATURE-COMPLETE`). Row order
/// is the binary variant ordinal, so a reordering — which no round-trip law can catch — shows up
/// here as a leading-byte mismatch. Rows `translateSelection` and `rotateSelection` were re-pinned when their `phase`/`reason` options joined the payload. `addNodalLoad`'s `None` case is pinned separately below because
/// `every_command()` only carries its `Some` shape.
#[semio_framework_async_macros::async_test]
async fn every_command_keeps_its_current_bytes() {
    use protocol::OpBinary;
    let expected = [
        "010000030005000000000000f03f0105000000000000004002050000000000000840",
        "010104026e31026e3203726f6405737465656c04000600010601020603030602",
        "01020406686561323030026e31026e3205737465656c050006010106020206030306000405000000000000e03f",
        "01030105537465656c030006000105000000da7c72484202050000806444ce3242",
        "0104010648454132303005000600010545f5d6c05609763f020554fc8458a258033f0305210ec81462e4eb3e040576830df4f521a43e",
        "010501026e310200060001160600020406080a",
        "010602046c697665026e3104000601010a020205000000000088b3c0030600",
        "01070102653104000600010500000000000000000205000000000000000003050000000000407fc0",
        "010802046465616404736f6c31030006010105000000000088b340020600",
        "01090108636f6e637265746508000500000000000000000105000000000000000002050000000000001040030500000000000000400405000000000000e03f05060006050000000000000000070402",
        "010a01044c697665020006000101",
        "010b0203554c531c5b5b2264656164222c312e33355d2c5b226c697665222c312e355d5d02000600010601",
        "010c010464656164020006000102",
        "010d000200040502050000000000003e40",
        "010e021273636f70653a313a343a6e6f6465323a6e311573636f70653a313a373a656c656d656e74323a653101000c0206000601",
        "010f010464656d6f01000600",
        "01100001000e0d03011503000000000000204000000000000008c000000000000014400215030000000000000000000000000000000000000000000000000305000000000000f43f",
        "0111020464656164056d6f64616c03000600010601020400",
        "01120303312e35026e31017803000601010602020600",
        "01130303302e3102653104726f6c6c03000601010602020600",
        "01140303302e33026e7505737465656c03000602010601020600",
        "01150305302e30303604617265610668656132303003000602010601020600",
        "011603027331047472756502747a03000600010602020601",
        "011703046178697304736f6c31017903000601010600020602",
        "011803052d313030301873636f70653a313a343a6c6f6164343a6c697665323a6c320576616c756503000601010602020600",
        "01190307496d706f736564046c697665046e616d6503000601010602020600",
        "011a0303312e35097465726d3a6c69766503756c7303000602010601020600",
        "011b020870696e67506f6e670c726573756c74732d6c656674040005000000000000e03f0102030600070601",
        "011c010c726573756c74732d6c65667401000600",
        "011d011273636f70653a313a343a6e6f6465323a6e3101000600",
        "011e021273636f70653a313a343a6e6f6465323a6e310673747265616d05000c0106000105000000000000e03f020500000000000000000305000000000000d0bf040601",
        "011f020561626f727404626c757207000c0001050000000000000000020500000000000000000305000000000000f03f04059a9999999999b93f050600060601",
        "0120011573636f70653a313a353a736f6c6964343a736f6c3104000c010600010500000000000000400205000000000000f03f0305000000000000f03f",
        "01210106726f74617465020006000101",
        "01220104786c737801000600",
        "01230000",
        "01240205612e63737602696402000600010601",
    ];
    let commands = every_command();
    assert_eq!(commands.len(), expected.len(), "the baseline hex list must cover every command row");
    for (command, expected) in commands.iter().zip(expected) {
        let bytes = command.encode_op().expect("encode");
        assert_eq!(bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>(), expected, "wire bytes changed for {}", command.command_id());
    }
    let nodal_load_without_case = Fem3dCommand::AddNodalLoad(add_nodal_load::AddNodalLoad { node_id: "n1".into(), dof: semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof::Tz, value: -5000.0, case_id: None });
    assert_eq!(nodal_load_without_case.encode_op().expect("encode").iter().map(|byte| format!("{byte:02x}")).collect::<String>(), "010601026e3103000600010a020205000000000088b3c0");
}

/// 🎫️ LAW: the leading token of every printed op line is the row's `dsl` wire keyword. Four rows
/// (`setActiveExample`/`setCamera`/`setResultDisplay`/`setResultAnimation`) prove the wire keyword is NOT simply the
/// kebab-cased command id — this is exactly what a missing `#[dsl(keyword = ..)]` on a payload struct
/// silently breaks (the record prints with no keyword at all and no longer parses).
#[semio_framework_async_macros::async_test]
async fn every_printed_op_line_starts_with_the_rows_wire_keyword() {
    let expected_keys = [
        "add-node",
        "add-bar",
        "add-frame",
        "add-material",
        "add-section",
        "add-support",
        "add-nodal-load",
        "add-member-udl",
        "add-area-load",
        "add-solid",
        "add-load-case",
        "add-combination",
        "set-self-weight",
        "set-analysis-settings",
        "remove-selection",
        "active-example",
        "camera",
        "result-display",
        "patch-node",
        "patch-element",
        "patch-material",
        "patch-section",
        "patch-support",
        "patch-solid",
        "patch-load",
        "patch-load-case",
        "patch-combination",
        "result-animation",
        "result-animation-tick",
        "focus-entity",
        "translate-selection",
        "rotate-selection",
        "scale-selection",
        "set-transform-gumball-flag",
        "export-media",
        "load-media-request",
        "import-media-file",
    ];
    let commands = every_command();
    assert_eq!(commands.len(), expected_keys.len(), "every command row names its wire keyword");
    for (command, expected) in commands.into_iter().zip(expected_keys) {
        let printed = protocol::OpText::print_op(&command);
        assert_eq!(printed.split(' ').next().unwrap_or_default(), expected, "wire keyword drifted for command {command:?}: {printed:?}");
    }
}
//#endregion 🔖️CommandSurface

//#region 🔖️ManifestSanity
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let json = semio_framework_pack_json::to_json_string(&create_fem3d_app());
    for id in [window_model::FEM3D_WINDOW_MODEL, window_results::FEM3D_WINDOW_RESULTS] {
        assert!(json.contains(id), "window kind {id} missing from the manifest: {json}");
    }
    assert!(json.contains(edit::MODE_ID), "mode {} missing from the manifest", edit::MODE_ID);
    assert!(json.contains("computation.fem3d"), "artifact kind missing from the manifest");
}

#[semio_framework_async_macros::async_test]
async fn manifest_labels_resolve_german_3d() {
    use semio_ui_locale::Locale;
    use semio_ui_locale::Terminology;
    let definition = create_fem3d_app();
    let window = definition.window_kinds.iter().find(|w| w.id == window_model::FEM3D_WINDOW_MODEL).expect("model window declared");
    assert_eq!(window.label.resolve(Terminology::Native, Locale::De), "Modell");
    let action = definition.commands.iter().find(|command| command.id == "addFrame").expect("addFrame declared");
    assert_eq!(action.label.resolve(Terminology::Native, Locale::De), "Rahmen hinzufügen");
    assert_eq!(action.label.resolve(Terminology::Native, Locale::En), "Add Frame");
}
/// ⌨️ LAW: undo binds Ctrl+Z and redo binds both Ctrl+Shift+Z and Ctrl+Y, the two redo chords desktop users reach for.
#[test]
fn history_keys_bind_undo_and_both_redo_chords() {
    let definition = create_fem3d_app();
    let bound = |action: &str| definition.keybindings.iter().filter(|binding| binding.action.action == action).map(|binding| binding.keys.as_str()).collect::<Vec<_>>();
    assert_eq!(bound("undo"), ["mod+z"]);
    assert_eq!(bound("redo"), ["mod+shift+z", "mod+y"]);
}
/// 🚀️ LAW: the bare `space` chord fires playback at once. The host opens a staged form instead of firing for an action with any user-facing argument, so every `setResultAnimation` argument is hidden; a visible one would make Space open a form and never toggle playback. The panel controls and the agent lane still pass the fields by name.
#[test]
fn the_space_chord_fires_playback_without_a_staged_form_3d() {
    let definition = create_fem3d_app();
    assert!(definition.keybindings.iter().any(|binding| binding.keys == "space" && binding.action.action == "setResultAnimation"), "space is bound to the playback toggle");
    let window = definition.window_kinds.iter().find(|window| window.id == window_results::FEM3D_WINDOW_RESULTS).expect("results window declared");
    let action = semio_framework::window_kind_actions(&definition, window).into_iter().find(|action| action.id == "setResultAnimation").expect("the results window declares setResultAnimation");
    assert!(!action.args.is_empty() && action.args.iter().all(|arg| arg.presentation == Some(semio_framework::ArgPresentation::Hidden)), "every argument is hidden: {:?}", action.args.iter().map(|arg| (&arg.id, &arg.presentation)).collect::<Vec<_>>());
    let model = definition.window_kinds.iter().find(|window| window.id == window_model::FEM3D_WINDOW_MODEL).expect("model window declared");
    assert!(semio_framework::window_kind_actions(&definition, model).iter().all(|action| action.id != "setResultAnimation"), "only the results window declares setResultAnimation, so the chord never addresses the focused model window");
}

/// 🧮️ LAW: every palette mutation's declared action args cover its command payload's required wire fields, each one either asked for or defaulted and every toggle starting on or off, so the action palette can always author a valid payload (language-neutral vectors in `🧮️action-args/🔣️.json`).
#[test]
fn every_mutation_action_declares_args_covering_its_payload() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧮️action-args/🔣️.json")).expect("language-neutral action-args fixture");
    let definition = create_fem3d_app();
    let actions = &definition.commands;
    let names = |value: &serde_json::Value| value.as_array().expect("array").iter().map(|item| item.as_str().expect("string").to_owned()).collect::<std::collections::BTreeSet<_>>();
    for (action_id, vector) in fixture.as_object().expect("object") {
        let action = actions.iter().find(|action| action.id == *action_id).unwrap_or_else(|| panic!("action {action_id} is declared by the manifest"));
        let declared = action.args.iter().map(|arg| arg.id.clone()).collect::<std::collections::BTreeSet<_>>();
        let required = action.args.iter().filter(|arg| arg.required).map(|arg| arg.id.clone()).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(declared, names(&vector["args"]), "action {action_id} declares exactly the payload's wire fields");
        assert_eq!(required, names(&vector["required"]), "action {action_id} marks the right args required");
        assert!(names(&vector["payloadRequired"]).is_subset(&declared), "action {action_id} covers every required payload field");
        for arg in action.args.iter().filter(|arg| names(&vector["payloadRequired"]).contains(&arg.id)) {
            assert!(arg.required != arg.default.is_some(), "action {action_id} arg {} is either asked for or defaulted, so Execute never waits on a field the form left blank", arg.id);
        }
        for arg in action.args.iter().filter(|arg| matches!(arg.schema, semio_framework::ArgSchema::Boolean)) {
            assert!(arg.default.is_some() && !arg.required, "action {action_id} toggle {} starts on or off, never unset", arg.id);
        }
    }
}
/// 🔗️ LAW: the palette's `addCombination.terms` argument is declared as plain text (not the `json` format, which a form would validate as JSON and so refuse `dead:1.35, live:1.5`) with a worked example, so a form authors exactly the values the command admits.
#[test]
fn the_combination_terms_argument_is_declared_as_plain_text_with_an_example() {
    let definition = create_fem3d_app();
    let action = definition.commands.iter().find(|command| command.id == "addCombination").expect("addCombination declared");
    let terms = action.args.iter().find(|arg| arg.id == "terms").expect("terms arg");
    assert!(!format!("{:?}", terms.schema).contains("Json"), "{:?}", terms.schema);
    assert!(terms.description.is_some(), "the form shows an example");
}
//#endregion 🔖️ManifestSanity

//#region 🔖️CrossCutting
/// 📡️ Disconnected mounted edits catch up through their original events without replacing sibling intent.
#[semio_framework_async_macros::async_test]
async fn mounted_peer_catch_up_preserves_independent_fields_and_deduplicates_events() {
    use semio_plugin::PluginApp;
    use crate::context::dispatch;
    use crate::context::fem3d_peer_app;
    async fn events(app: &context::Fem3dApp) -> Vec<protocol::MutationEnvelope> {
        let files = app.document_pack().await.expect("export mounted peer");
        let parsed = store::os_store::text_format::parse_document_pack::<Fem3dSnapshot, Fem3dMutation>(&files.pack, &files.spr, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.expect("read retained peer events");
        let mut envelope = parsed.into_envelope();
        let mut events = Vec::new();
        for edit in envelope.vcs.edits.iter() {
            events.extend(store::os_spr::mutation_envelope_from_edit::<Fem3dSnapshot, Fem3dMutation>(edit, &protocol::ArtifactId(envelope.id.clone()), &protocol::SchemaId(envelope.schema.clone())).expect("original causal envelope"));
        }
        events.extend(envelope.transitions.iter().cloned());
        envelope.retire_unadopted();
        events
    }
    let fixture: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(include_str!("../../🕹️interaction/🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("peer vectors");
    let row = &fixture["peerCatchUp"];
    let mut first = fem3d_peer_app("fem3d-peer-a");
    let mut second = fem3d_peer_app("fem3d-peer-b");
    dispatch(&mut first, Fem3dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: semio_s_artifact_fem_3d_io::examples::demo::ID.into() })).await;
    let genesis = first.document_pack().await.expect("export the shared genesis");
    semio_plugin::artifact_app_laws::join_document(&mut second.0, &genesis, &mut semio_plugin::artifact_app_laws::fixture_identity(), second.1.cx()).await.expect("the second peer joins the shared document");
    assert_eq!(first.0.document_identity(), second.0.document_identity());
    let target = row["id"].as_str().expect("target id");
    let base = first.snapshot().expect("genesis");
    assert_eq!(base, second.snapshot().expect("same genesis"));
    let before = base.nodes.iter().find(|node| node.id.as_str() == target).expect("fixture target");
    assert_eq!(before.x, row["before"]["x"].as_f64().expect("x"));
    assert_eq!(before.y, row["before"]["y"].as_f64().expect("y"));
    dispatch(&mut first, Fem3dCommand::PatchNode(patch_node::PatchNode { id: target.into(), field: "x".into(), value: row["after"]["x"].as_f64().expect("authored x").to_string() })).await;
    dispatch(&mut second, Fem3dCommand::PatchNode(patch_node::PatchNode { id: target.into(), field: "y".into(), value: row["after"]["y"].as_f64().expect("authored y").to_string() })).await;
    assert_ne!(first.snapshot().expect("disconnected first"), second.snapshot().expect("disconnected second"));
    let from_first = protocol::encode_envelopes(&events(&first).await);
    let from_second = protocol::encode_envelopes(&events(&second).await);
    first.0.ingest_operations(&from_second, &mut semio_plugin::artifact_app_laws::fixture_identity(), first.1.cx()).await.expect("reconnect first");
    second.0.ingest_operations(&from_first, &mut semio_plugin::artifact_app_laws::fixture_identity(), second.1.cx()).await.expect("reconnect second");
    let combined = first.snapshot().expect("combined first");
    assert_eq!(combined, second.snapshot().expect("combined second"));
    let node = combined.nodes.iter().find(|node| node.id.as_str() == target).expect("combined target");
    assert_eq!(node.x, row["after"]["x"].as_f64().expect("x"));
    assert_eq!(node.y, row["after"]["y"].as_f64().expect("y"));
    assert_eq!(node.z, before.z);
    let log_before = events(&first).await.len();
    let duplicates = first.0.ingest_operations(&from_second, &mut semio_plugin::artifact_app_laws::fixture_identity(), first.1.cx()).await.expect("duplicate catch-up");
    assert_eq!(duplicates.len(), 1);
    assert_eq!(first.snapshot().expect("unchanged duplicate"), combined);
    assert_eq!(events(&first).await.len(), log_before);
    assert_eq!(events(&first).await.len(), events(&second).await.len());
}

#[semio_framework_async_macros::async_test]
async fn undo_restores_document_after_add_node() {
    let mut app = fem3d_app();
    let before = app.snapshot().expect("snapshot").nodes.len();
    assert_undo_redo_round_trip(&mut app.0, Fem3dCommand::AddNode(add_node::AddNode { x: 1.0, y: 2.0, z: 3.0 }), |app| app.snapshot().expect("snapshot").nodes.len(), before, before + 1, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

/// 🛡️ The same round trip for `addSupport`, the verb 🏗️fem3d's own bar presses. B3f measured it
/// applying (`edits 0 → 1`) and then NOT undoing — four routes pressed, every one answered `ok`, no
/// `Undo` ledger row, the guest republishing an identical revision five times with zero refusals —
/// while the identical binary's 🏗️fem2d bar undid cleanly (2026-09-20). `addSupport` is the verb the
/// live tree row emits with an EMPTY `node_id`, which is the shape this law pins.
#[semio_framework_async_macros::async_test]
async fn undo_restores_document_after_add_support() {
    let mut app = fem3d_app();
    let node_id = app.snapshot().expect("snapshot").nodes.iter().next().map(|node| node.id.get().clone()).expect("the bundled example has nodes");
    let before = app.snapshot().expect("snapshot").supports.len();
    assert_undo_redo_round_trip(&mut app.0, Fem3dCommand::AddSupport(add_support::AddSupport { node_id, fixed: semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof::ALL.to_vec() }), |app| app.snapshot().expect("snapshot").supports.len(), before, before + 1, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())
    .await;
}

/// 🧿️ The EMPTY-`node_id` shape the live tree row emits when nothing is selected: it must not
/// journal a history row it cannot apply. B3f's bar read `edits 0 → 1` as a real mutation and then
/// found undo silently declining — the phantom-edit signature.
#[semio_framework_async_macros::async_test]
async fn add_support_without_a_node_does_not_journal_a_phantom_edit() {
    let mut app = fem3d_app();
    let before = app.snapshot().expect("snapshot").supports.len();
    let refusal = crate::context::dispatch_refused(&mut app, Fem3dCommand::AddSupport(add_support::AddSupport { node_id: String::new(), fixed: semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof::ALL.to_vec() })).await;
    let after = app.snapshot().expect("snapshot").supports.len();
    assert!(refusal.contains("fem3d.reference.node-unknown"), "a support with no node is refused by name: {refusal}");
    assert_eq!(after, before, "a support with no node must not reach the document: {refusal}");
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_renders_a_diagnostic_instead_of_panicking() {
    use crate::context::render;
    let mut app = fem3d_app();
    assert!(render(&mut app, "fem3d.play.nope").contains("Unknown body"));
}
//#endregion 🔖️CrossCutting

//#region 🔖️MediaPorts
/// 🎞️ `"results:out"` runs every load case fresh and returns a `Structured` JSON payload — build a
/// doc with the bundled example (which has load cases), export, assert the JSON round-trips through
/// the first-party value codec and names a case id.
#[semio_framework_async_macros::async_test]
async fn export_media_results_out_returns_solved_json_for_every_case_3d() {
    let mut app: Fem3dApp = fem3d_app();
    dispatch(&mut app, Fem3dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: semio_s_artifact_fem_3d_io::examples::demo::ID.into() })).await;
    let snapshot = app.snapshot().expect("snapshot");
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let media = Fem3dPlayApp::export_media("results:out", &doc).expect("results:out exports");
    assert_eq!(media.media_type.class, MediaClass::Data);
    assert_eq!(media.media_type.form, MediaForm::Value);
    let MediaPayload::Structured { schema, json } = media.payload else { panic!("expected a Structured payload") };
    assert_eq!(schema, "computation.fem3d");
    let value = semio_framework_pack_json::parse(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("results:out payload is valid JSON");
    let dead = semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target("loadCase", "dead").expect("canonical load case target");
    assert!(value.get(dead.as_str()).is_some(), "expected the example fixture's dead case in the results map: {json}");
    assert!(value[dead.as_str()].get("displacements").is_some(), "expected a displacements array: {json}");
}

/// 📤️ `"results:out"` on a document with no load cases errors rather than panicking or returning an
/// empty payload.
#[semio_framework_async_macros::async_test]
async fn export_media_results_out_errors_without_load_cases_3d() {
    let snapshot = crate::context::Retiring::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::empty_fem3d_snapshot());
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&*snapshot, &history);
    let err = Fem3dPlayApp::export_media("results:out", &doc).expect_err("no load cases should error");
    assert!(matches!(err, MediaError::Payload(..)));
}

/// 🔓️ `"geometry:in"` decodes an extruded-footprint JSON contract into a new `FemSolid` operation.
#[semio_framework_async_macros::async_test]
async fn import_media_geometry_in_adds_a_new_solid_3d() {
    let mut app: Fem3dApp = context::fem3d_empty_app().await;
    dispatch(&mut app, Fem3dCommand::AddMaterial(add_material::AddMaterial { nu: None, rho: None, alpha: None, name: "Concrete".into(), e: 30e9, g: 12.5e9 })).await;
    let snapshot = app.snapshot().expect("snapshot");
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::with_operation(&snapshot, &history, semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "fem3d-law".into(), operation_id: 1, generation: 1, canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: "fem3d-law:local-operation".into() });
    let json = semio_framework_pack_json::json!({
        "outline": [[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]],
        "holes": [],
        "baseZ": 0.5,
        "height": 3.0,
        "layers": 2,
    })
    .to_string();
    let media = Media { media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Any }, payload: MediaPayload::Structured { schema: "geometry".into(), json } };
    let emit = Fem3dPlayApp::import_media("geometry:in", &media, &doc).expect("geometry:in imports");
    assert_eq!(emit.artifact_mutations.len(), 1);
    match &emit.artifact_mutations[0] {
        Fem3dMutation::CreateSolid(semio_s_artifact_fem_3d_mesh_solids::standards::v1::subsets::any::schema::mutations::create_solid::CreateSolid { solid, .. }) => {
            assert_eq!(solid.outline, vec![[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]]);
            assert_eq!(solid.base_z, 0.5);
            assert_eq!(solid.height, 3.0);
            assert_eq!(solid.layers, 2);
            assert_eq!(solid.material_id, snapshot.materials[0].id.as_str());
        }
        _ => panic!("expected CreateSolid"),
    }
}

#[semio_framework_async_macros::async_test]
async fn fem3d_io_matches_declared_artifact_identity_3d() {
    let io = Fem3dPlayApp::io().expect("fem3d declares typed media I/O");
    assert_eq!(io.artifact.id, "3d.fem");
    assert!(io.ports.iter().any(|port| port.id == "geometry:in"));
    assert!(io.ports.iter().any(|port| port.id == "results:out"));
}

/// 🔌️ Wave-1's `required: true` unwired-input enforcement (`validate_edge_kinds`) lives in the run
/// crate, not here — this test only proves the port DECLARATION is correct; the cross-crate
/// enforcement is exercised at the run-crate level.
#[semio_framework_async_macros::async_test]
async fn fem3d_io_declares_geometry_in_and_results_out_ports() {
    let io = fem3d_io();
    assert_eq!(io.artifact_schema, semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FEM_3D_SCHEMA);
    assert_eq!(io.artifact_media_type.class, MediaClass::ThreeD);
    assert_eq!(io.artifact_media_type.form, MediaForm::Any);
    assert_eq!(io.artifact.id, "3d.fem");
    assert_eq!(io.artifact.component_kind, "fem3d");

    let geometry_in = io.ports.iter().find(|port| port.id == "geometry:in").expect("geometry:in declared");
    assert_eq!(geometry_in.direction, semio_plugin::MediaPortDirection::In);
    assert!(geometry_in.required, "geometry:in is a required input port");
    assert_eq!(geometry_in.media_type.class, MediaClass::ThreeD);
    assert_eq!(geometry_in.media_type.form, MediaForm::Any);
    assert_eq!(geometry_in.multiplicity, semio_framework::PortMultiplicity::One);

    let results_out = io.ports.iter().find(|port| port.id == "results:out").expect("results:out declared");
    assert_eq!(results_out.direction, semio_plugin::MediaPortDirection::Out);
    assert!(!results_out.required, "results:out is optional");
    assert_eq!(results_out.kind_id.as_deref(), Some("computation.fem3d"));
    assert_eq!(results_out.media_type.class, MediaClass::Data);
    assert_eq!(results_out.media_type.form, MediaForm::Value);
}
//#endregion 🔖️MediaPorts

//#region 🎬️SceneRender
#[semio_framework_async_macros::async_test]
async fn fem3d_camera_scene_encoding_preserves_the_typed_pose() {
    let camera = semio_s_artifact_fem_3d_scene::viewport::INITIAL;
    let decoded = semio_framework_pack_json::from_json_str::<semio_os_kernel::Viewport3dOrbit>(&semio_s_artifact_fem_3d_scene::viewport::scene_camera_json(&camera), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(decoded, camera);
    let custom = semio_os_kernel::Viewport3dOrbit { position: [8.0, -3.0, 5.0], target: [0.0; 3], zoom: 1.25, up: None };
    assert_eq!(semio_framework_pack_json::from_json_str::<semio_os_kernel::Viewport3dOrbit>(&semio_s_artifact_fem_3d_scene::viewport::scene_camera_json(&custom), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap(), custom);
}
//#endregion 🎬️SceneRender
use store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory;
use semio_framework::InteractiveJobClassification;
use semio_framework::ToolJobFactory;
use semio_s_artifact_fem_3d_editor::editor::fem3d::create_fem3d_app;
use semio_s_artifact_fem_3d_editor::editor::fem3d::fem3d_io;
use semio_s_artifact_fem_3d_editor::editor::fem3d::fem3d_retained_contract;
use semio_s_artifact_fem_3d_editor::editor::fem3d::modes::edit;
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dArtifactPreparationFactory;
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dRetainedCommandJobFactory;
use semio_s_artifact_fem_3d_editor::editor::fem3d::FEM3D_ARTIFACT_STORE_MAXIMUM_BYTES;
use semio_s_artifact_fem_3d_editor::editor::fem3d::FEM3D_RETAINED_DECODED_ITEMS;
use semio_s_artifact_fem_3d_editor::editor::fem3d::FEM3D_RETAINED_OUTPUT_BYTES;
use semio_s_artifact_fem_3d_editor::editor::fem3d::FEM3D_RETAINED_PUBLICATION_CONTRACTS;
use semio_s_artifact_fem_3d_editor::editor::fem3d::FEM3D_RETAINED_RAW_BYTES;
use semio_s_artifact_fem_3d_editor::editor::fem3d::FEM3D_RETAINED_TOOL_IDS;
use semio_s_artifact_fem_3d_editor::editor::fem3d::FEM3D_RETAINED_WORK_ITEMS;
use semio_s_artifact_fem_3d_editor::editor::fem3d::FEM3D_WINDOW_COMMAND_VALUE_BYTES;
use semio_s_artifact_fem_3d_editor::editor::fem3d::commands::focus_entity;
use semio_s_artifact_fem_3d_editor::editor::fem3d::commands::gumball::rotate_selection;
use semio_s_artifact_fem_3d_editor::editor::fem3d::commands::gumball::scale_selection;
use semio_s_artifact_fem_3d_editor::editor::fem3d::commands::gumball::set_transform_gumball_flag;
use semio_s_artifact_fem_3d_editor::editor::fem3d::commands::gumball::translate_selection;
use semio_s_artifact_fem_3d_editor::editor::fem3d::commands::result_animation_tick;
use semio_s_artifact_fem_3d_editor::editor::fem3d::commands::set_result_animation;
use semio_s_artifact_fem_3d_editor::editor::fem3d::commands::set_result_display;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_area_load;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_bar;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_combination;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_frame;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_load_case;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_member_udl;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_nodal_load;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_node;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_section;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_solid;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_combination;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_element;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_load;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_load_case;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_material;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_section;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_solid;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_support;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::remove_selection;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_analysis_settings;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_self_weight;
#[cfg(test)] use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::set_active_example;
#[cfg(test)] use semio_s_artifact_fem_3d_editor::editor::fem3d::commands::set_camera;
#[cfg(test)] use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_node;
#[cfg(test)] use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_support;
#[cfg(test)] use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_material;
#[cfg(test)] use semio_s_artifact_fem_3d_editor_model_window::editor::fem3d::modes::edit::windows::model as window_model;
#[cfg(test)] use semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results as window_results;
#[cfg(test)] use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
#[cfg(test)] use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
#[cfg(test)] use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dPlayApp;
#[cfg(test)] use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;

/// 👥️ The mounted camera and declared interaction use the shared transport and retire on departure.
#[semio_framework_async_macros::async_test]
async fn mounted_camera_and_interaction_presence_reach_peers_without_document_edits() {
    use semio_framework_value::DslValue;
    use semio_plugin::PluginApp;
    use semio_framework_value::FromValue;
    use semio_os_kernel::ActorId;
    use semio_os_kernel::LOCAL_ACTOR_ID;
    use semio_plugin::artifact_app_laws::capture_fixture_window_config;
    use semio_plugin::artifact_app_laws::close_registered_fixture_app;
    use semio_plugin::artifact_app_laws::dispatch_fixture_action;
    use semio_plugin::artifact_app_laws::dispatch_original_fixture_command;
    use semio_plugin::artifact_app_laws::fixture_identity;
    use semio_plugin::artifact_app_laws::fixture_mounted_policy;
    use semio_plugin::artifact_app_laws::meta;
    use semio_plugin::artifact_app_laws::new_app_with_registry_boxed;
    use semio_plugin::artifact_app_laws::publish_fixture_presence_roster;
    use semio_plugin::artifact_app_laws::settle_registered_typed_operation;
    use semio_plugin::artifact_app_laws::OriginalFixtureScope;
    use semio_plugin::INTERACTION_SELECT_ACTION_ID;
    use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_entity_target;
    use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_GRANULARITY_NODE;
    use semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::FEM3D_INTERACTION_DOMAIN;
    use semio_s_artifact_fem_3d_editor_model_window::editor::fem3d::modes::edit::windows::model::config::Fem3dModelWindowConfigOwner;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👥️presence/📷️camera/🧪️tests/🧫️fixtures/🔣️.json")).expect("portable shared presence fixture");
    let expected = protocol::PresenceWindowView::from_value(DslValue::from(&fixture["admission"][1]["value"])).expect("admitted shared camera");
    let protocol::PresenceViewKind::Orbit { position, target, up, .. } = expected.kind else { panic!("portable orbit pose") };
    let policy = fixture_mounted_policy();
    let mut identity = fixture_identity();
    let mut scope = OriginalFixtureScope::admit();
    let mut source = new_app_with_registry_boxed::<EditorApp<Fem3dPlayApp>>(context::manifest, ActorId(LOCAL_ACTOR_ID.into()), policy, &mut identity).await;
    let mut peer = new_app_with_registry_boxed::<EditorApp<Fem3dPlayApp>>(context::manifest, ActorId(LOCAL_ACTOR_ID.into()), policy, &mut identity).await;
    let mut action = meta(LOCAL_ACTOR_ID);
    source.bind_instance_id(action.instance_id).await;
    peer.bind_instance_id(action.instance_id + 1).await;
    let source_before = source.document_pack().await.expect("source document");
    let peer_before = peer.document_pack().await.expect("peer document");
    let selected = {
        let snapshot = source.snapshot_ref();
        let node = snapshot.nodes.iter().next().expect("bundled structural node");
        fem3d_entity_target(FEM3D_GRANULARITY_NODE, node.id.as_str()).expect("canonical node target")
    };
    let view = ViewModel {
        window_id: Some(expected.window_id.clone()),
        window_instances: vec![semio_plugin::ViewWindowInstance { id: expected.window_id.clone(), window_kind_id: window_model::FEM3D_WINDOW_MODEL.into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    action.view_state = Some(view.clone().into());
    let pose = semio_os_kernel::Viewport3dOrbit { position, target, up: Some(up), zoom: 1.0 };
    let camera = Fem3dCommand::SetCamera(set_camera::SetCamera { camera: pose });
    dispatch_original_fixture_command(&mut *source, &camera, &action, policy, &mut identity, scope.cx()).await.expect("dispatch model camera");
    settle_registered_typed_operation(&mut *source, action.instance_id, policy, &mut identity, scope.cx()).await.expect("commit model camera");
    let config = capture_fixture_window_config::<Fem3dModelWindowConfigOwner, _, _>(&mut *source, &view).await.expect("capture model camera").expect("window config");
    assert_eq!(config.camera, pose);
    let selection = serde_json::json!([{ "granularity": FEM3D_GRANULARITY_NODE, "id": selected }]).to_string();
    let args = DslValue::object([
        ("domainId".into(), DslValue::String(FEM3D_INTERACTION_DOMAIN.into())),
        ("merge".into(), DslValue::String("replace".into())),
        ("method".into(), DslValue::String("pick".into())),
        ("targets".into(), DslValue::String(selection)),
    ]);
    let admitted = dispatch_fixture_action(&mut *source, INTERACTION_SELECT_ACTION_ID, Some(args), &action, &mut identity, scope.cx(), policy.maintenance).await.expect("select model node");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut *source, admitted, scope.cx()).await.expect("settle model node selection");
    let local = source.ephemeral_snapshot().await;
    let interaction = protocol::decode_presence_interaction(&local.interaction, &mut 0).await.expect("source interaction is published");
    assert!(interaction.domains.iter().any(|domain| domain.domain == FEM3D_INTERACTION_DOMAIN && domain.selected == [selected.clone()]));
    assert_eq!(source.document_pack().await.expect("source document after publication"), source_before);
    let remote = protocol::PresencePeer {
        actor: "fem3d-source".into(), connected_at_ms: 1, label: None, presence_pack: None,
        user_id: None, role: None, drag_ghost_json: None, interaction: Some(interaction.clone()),
        color: Some(1), surface: None, views: vec![expected.clone()], ui: None, tool_run: None,
        principal_kind: None, active_tool: None, history_edit: None, typing: Vec::new(),
    };
    let bytes = protocol::encode_presence_peer(&remote).await;
    let received = protocol::decode_presence_peer(&bytes).await.expect("shared peer wire");
    assert_eq!(received.views, [expected]);
    assert!(publish_fixture_presence_roster(&mut *peer, 1, Some(9), &[received], 1_000, scope.cx(), policy.maintenance).await.is_none());
    assert!(peer.roster.peer_presence_root().iter().any(|(actor, presence)| actor == "fem3d-source" && presence.interaction.as_ref() == Some(&interaction)));
    assert_eq!(peer.document_pack().await.expect("peer document after delivery"), peer_before);
    assert!(publish_fixture_presence_roster(&mut *peer, 2, Some(9), &[], 2_000, scope.cx(), policy.maintenance).await.is_none());
    assert!(peer.roster.peer_presence_root().is_empty());
    assert_eq!(peer.document_pack().await.expect("peer document after departure"), peer_before);
    close_registered_fixture_app(&mut *source, policy, scope.cx()).expect("retire source");
    close_registered_fixture_app(&mut *peer, policy, scope.cx()).expect("retire peer");
}

#[path = "../🪧️pane-smoke/🦀️.rs"]
mod pane_smoke;

/// 📚️ LAW: the `setActiveExample` palette options are the Artifact panel combobox rows: the empty example, then every registered example in registration order, each with one canonical name per language (language-neutral fixture `🧫️fixtures/📚️example-options/🔣️.json`).
#[test]
fn set_active_example_options_equal_the_combobox_options() {
    use semio_ui_locale::Locale;
    use semio_ui_locale::Terminology;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📚️example-options/🔣️.json")).expect("language-neutral example-options fixture");
    let definition = create_fem3d_app();
    let action = definition.commands.iter().find(|action| action.id == "setActiveExample").expect("setActiveExample is declared");
    let arg = action.args.iter().find(|arg| arg.id == "exampleId").expect("exampleId is declared");
    let semio_plugin::ArgSchema::String { options, .. } = &arg.schema else { panic!("exampleId is a select: {:?}", arg.schema) };
    let declared: Vec<(String, String, String)> = options.iter().map(|option| (option.value.clone(), option.label.resolve(Terminology::Native, Locale::En).to_string(), option.label.resolve(Terminology::Native, Locale::De).to_string())).collect();
    let vector: Vec<(String, String, String)> = fixture["options"].as_array().expect("options").iter().map(|row| (row["id"].as_str().expect("id").to_owned(), row["en"].as_str().expect("en").to_owned(), row["de"].as_str().expect("de").to_owned())).collect();
    assert_eq!(declared, vector, "the palette action offers exactly the fixture's options");
    let mut combobox = vec![(semio_s_fem_app_surface::EMPTY_EXAMPLE_ID.to_owned(), semio_s_fem_app_surface::no_example_label().resolve(Terminology::Native, Locale::En).to_string(), semio_s_fem_app_surface::no_example_label().resolve(Terminology::Native, Locale::De).to_string())];
    combobox.extend(semio_s_artifact_fem_3d_io::examples::sources().iter().map(|example| (example.id().to_owned(), example.label().resolve(Terminology::Native, Locale::En).to_string(), example.label().resolve(Terminology::Native, Locale::De).to_string())));
    assert_eq!(declared, combobox, "the palette action and the combobox derive from one registry");
    assert_eq!(arg.default.as_ref().and_then(|value| value.as_str()), fixture["default"].as_str(), "the declared default is the boot example");
}
