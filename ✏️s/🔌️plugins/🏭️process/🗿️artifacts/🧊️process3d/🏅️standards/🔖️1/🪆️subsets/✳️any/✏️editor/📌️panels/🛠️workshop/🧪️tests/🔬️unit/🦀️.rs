extern crate semio_os_kernel as store;
use semio_s_artifact_process_process3d_harness as context;
#[path = "🧩️contributions/🦀️.rs"]
mod contributions;
use semio_s_artifact_process_process3d_panels::workshop::*;
use semio_s_artifact_process_process3d_kit::iconed_tree_item_with_action;
use semio_s_artifact_process_process3d_kit::{SharedUtf8, installed_catalogs};
use semio_s_artifact_process_process3d_kit::process3d_action;
use semio_s_artifact_process_process3d_kit::editor::process3d::terminology::Process3dLabels;
use semio_s_artifact_process_process3d_kit::{PROCESS3D_GRANULARITY_OBJECT, PROCESS3D_INTERACTION_DOMAIN, PROCESS_3D_PLAY_APP_ID};
use semio_s_artifact_process_process3d_model::{snapshot::MachineCatalog, snapshot::Process3dSnapshot, snapshot::WorkshopMachine};
use semio_plugin::row_action;
use semio_plugin::row_target;
use semio_plugin::tree_item;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::RowActionPlacement;
use semio_plugin::UiAssemblyResult;
use semio_s_artifact_process_process3d_commands::{workshop::add_workshop_machine, workshop::remove_workshop_machine};
use semio_s_artifact_process_process3d_panels::catalogue;
use semio_s_artifact_process_process3d_editor::Process3dCommand;

#[semio_framework_async_macros::async_test]
async fn definition_binds_a_workshop_panel_tab_to_this_body_key() {
    let definition = definition();
    assert_eq!(definition.body_key.as_deref(), Some(PROCESS_3D_PLAY_BODY_WORKSHOP));
}

/// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14): installing a machine no longer
/// auto-selects it (selection is framework-owned now, unreachable from `Emit` — see this file's
/// `render` doc comment); this asserts the still-real document mutation and its `"machine:{id}"`
/// tree item.
#[semio_framework_async_macros::async_test]
async fn add_workshop_machine_action_installs() {
    let mut app = context::app();
    let (_, receipt) = context::settled_dispatch(&mut app, Process3dCommand::AddWorkshopMachine(add_workshop_machine::AddWorkshopMachine { catalog_id: "metal".into(), machine_id: "chopSaw".into() }));
    assert!(context::published_a_document_mutation(&receipt), "adding an uninstalled catalog machine must emit an operation");
    let document = app.snapshot().expect("snapshot");
    assert!(document.workshop.machines.iter().any(|machine| machine.id == "chopSaw"), "chopSaw should now be in the workshop");
    let rendered = context::render(&mut app, PROCESS_3D_PLAY_BODY_WORKSHOP);
    assert!(rendered.contains("machine:chopSaw"), "expected the newly installed machine's canonical target id in the tree: {rendered}");
}

#[semio_framework_async_macros::async_test]
async fn add_workshop_machine_action_is_idempotent_when_already_installed() {
    let mut app = context::app();
    context::dispatch(&mut app, Process3dCommand::AddWorkshopMachine(add_workshop_machine::AddWorkshopMachine { catalog_id: "metal".into(), machine_id: "chopSaw".into() }));
    let count_after_first = app.snapshot().expect("snapshot").workshop.machines.len();
    let (_, receipt) = context::settled_dispatch(&mut app, Process3dCommand::AddWorkshopMachine(add_workshop_machine::AddWorkshopMachine { catalog_id: "metal".into(), machine_id: "chopSaw".into() }));
    assert!(!context::published_a_document_mutation(&receipt), "adding an already-installed machine must be a no-op");
    assert_eq!(app.snapshot().expect("snapshot").workshop.machines.len(), count_after_first);
}

#[semio_framework_async_macros::async_test]
async fn remove_workshop_machine_action_removes_the_machine() {
    let mut app = context::app();
    context::dispatch(&mut app, Process3dCommand::AddWorkshopMachine(add_workshop_machine::AddWorkshopMachine { catalog_id: "metal".into(), machine_id: "chopSaw".into() }));
    let (_, receipt) = context::settled_dispatch(&mut app, Process3dCommand::RemoveWorkshopMachine(remove_workshop_machine::RemoveWorkshopMachine { id: "chopSaw".into() }));
    assert!(context::published_a_document_mutation(&receipt), "removing an installed machine must reach the document lane");
    let document = app.snapshot().expect("snapshot");
    assert!(!document.workshop.machines.iter().any(|machine| machine.id == "chopSaw"));
    let rendered = context::render(&mut app, PROCESS_3D_PLAY_BODY_WORKSHOP);
    assert!(!rendered.contains("machine:chopSaw"), "removing the machine must drop its tree item: {rendered}");
}

#[semio_framework_async_macros::async_test]
async fn catalogue_reflects_workshop_after_machine_removal() {
    let mut app = context::app();
    context::install_catalog_machine(&mut app, "wood", "circularSaw");
    let open_wood = |app: &mut context::Process3dApp| context::render_open(app, catalogue::PROCESS_3D_PLAY_BODY_CATALOGUE, &["process3d-play-catalogue.wood"]);
    let before = open_wood(&mut app);
    assert!(before.contains("Circular Saw"));
    context::dispatch(&mut app, Process3dCommand::RemoveWorkshopMachine(remove_workshop_machine::RemoveWorkshopMachine { id: "circularSaw".into() }));
    let after = open_wood(&mut app);
    assert!(!after.contains("Circular Saw"), "removed machine must disappear from the catalogue tree");
}

/// ⚖️ The four-extension pack renders each active catalog id once.
#[semio_framework_async_macros::async_test]
async fn the_real_extension_pack_renders_each_catalog_section_once() {
    let mut app = context::app();
    let pack = context::demonstrator_contributions_pack();
    let receipt = context::install_contributions(&mut app, pack.clone());
    assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Config));
    let rendered = context::render(&mut app, PROCESS_3D_PLAY_BODY_WORKSHOP);
    let marker = "\"key\":\"process3d-play-workshop.catalog.";
    let mut rendered_ids: Vec<String> = Vec::new();
    for (index, _) in rendered.match_indices(marker) {
        let rest = &rendered[index + marker.len()..];
        rendered_ids.push(rest[..rest.find('"').expect("section key terminator")].to_string());
    }
    let mut unique = rendered_ids.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(rendered_ids.len(), unique.len(), "no catalog id may open two sections: {rendered_ids:?}");
    assert!(rendered_ids.iter().any(|id| id == "metal"), "the metal catalog still has machines left to add: {rendered_ids:?}");
    let active: Vec<String> = installed_catalogs(&[SharedUtf8::from(pack)]).iter().map(|catalog| catalog.catalog_id().to_string()).collect();
    assert!(rendered_ids.iter().all(|id| active.contains(id)), "all sections come from active catalogs: {rendered_ids:?}");
}

/// 🔧 `measure_for_capability` sizing a cut tool from a capability's own edited parameter,
/// asserted directly (the full "edit a machine parameter, then AddStep, then read the sized
/// tool back off the document" path is covered end to end by the `🎮️commands/🪜️step` tests).
#[semio_framework_async_macros::async_test]
async fn workshop_machine_parameter_edit_sizes_the_capability_measure() {
    use semio_s_artifact_process_process3d_inferences::measure_for_capability;
    use semio_s_artifact_process_process3d_model::{snapshot::Capability, snapshot::CapabilityDuration, snapshot::CapabilityParameter, snapshot::CatalogText, snapshot::MeasureRecipe, snapshot::ParameterUnit, snapshot::ProcessMeasure, snapshot::WorkingSolid};
    let capability = Capability {
        id: "crosscut".into(),
        label: CatalogText::new("Crosscut", "Querschnitt"),
        description: CatalogText::new("Crosscuts.", "Quert."),
        icon_id: "scissors".into(),
        recipe: MeasureRecipe::DiscCut { diameter: "bladeDiameter".into(), kerf: "kerf".into(), orientation: Default::default() },
        parameters: vec![
            CapabilityParameter { id: "bladeDiameter".into(), label: CatalogText::new("Blade Diameter", "Sägeblattdurchmesser"), value: 0.4, unit: ParameterUnit::Length, min: 0.05, max: 1.0, step: 0.01 },
            CapabilityParameter { id: "kerf".into(), label: CatalogText::new("Kerf", "Schnittfuge"), value: 0.002, unit: ParameterUnit::Length, min: 0.001, max: 0.01, step: 0.001 },
        ],
        rules: Vec::new(),
        duration: CapabilityDuration { setup_seconds: 0.0, seconds_per_cubic_meter: 0.0 },
    };
    let measure = measure_for_capability(&capability, None);
    let ProcessMeasure::Cut { tool: WorkingSolid::Cylinder { radius, .. }, .. } = measure else {
        panic!("expected a cylinder cut tool, got {measure:?}");
    };
    assert!((radius - 0.2).abs() < 1e-9, "edited blade diameter 0.4 should size the tool to radius 0.2, got {radius}");
}

//#region 🪟️WindowLaws
use semio_plugin::{TreeWindowRequest, TreeWindows, ViewModel};

/// 🔎️ `(total, offset, row keys)` of one container, read off a projected body.
fn container_of(json: &str, key: &str) -> (u64, u64, Vec<String>) {
    fn walk(node: &serde_json::Value, key: &str) -> Option<serde_json::Value> {
        if node["key"].as_str() == Some(key) {
            return Some(node.clone());
        }
        node["children"].as_array().and_then(|children| children.iter().find_map(|child| walk(child, key)))
    }
    let projection: serde_json::Value = serde_json::from_str(json).expect("workshop projection json");
    let node = walk(&projection, key).unwrap_or_else(|| panic!("{key} is not in the rendered workshop: {json}"));
    let window = node["component"]["window"].as_object().unwrap_or_else(|| panic!("{key} stamps no window: {json}"));
    (
        window.get("total").and_then(serde_json::Value::as_u64).unwrap_or_default(),
        window.get("offset").and_then(serde_json::Value::as_u64).unwrap_or_default(),
        node["children"].as_array().cloned().unwrap_or_default().iter().map(|row| row["key"].as_str().unwrap_or_default().to_string()).collect(),
    )
}

/// 🌾️ A workshop an order of magnitude past any viewport: 60 installed machines.
fn oversized_workshop() -> semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot {
    use semio_s_artifact_process_process3d_model::{snapshot::Workshop, snapshot::WorkshopMachine};
    let mut fixture = semio_s_artifact_process_process3d_model::snapshot::empty_process3d_snapshot();
    fixture.workshop = Workshop {
        machines: (0..60)
            .map(|index| WorkshopMachine { id: format!("machine-{index:03}"), label: semio_s_artifact_process_process3d_model::snapshot::CatalogText::new(format!("Machine {index}"), format!("Maschine {index}")), description: Default::default(), icon_id: "scissors".into(), catalog_id: None, capabilities: Vec::new() })
            .collect(),
    };
    fixture
}

/// 🚚️ Reads through the retiring PROJECTION, never `serde_json::to_string` on a `BuiltNode`.
fn project(fixture: &semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot, windows: &TreeWindows<'_>) -> String {
    let labels = semio_s_artifact_process_process3d_kit::editor::process3d::terminology::process3d_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let node = render(fixture, "[]", labels, windows).expect("workshop renders");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("workshop projection")
}

fn window_view(node_key: &str, open: Option<bool>, offset: u32, rows: u32) -> ViewModel {
    ViewModel { tree_windows: vec![TreeWindowRequest { body_key: PROCESS_3D_PLAY_BODY_WORKSHOP.into(), node_key: node_key.into(), open, offset, rows }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
}

/// ⚖️ LAW (a): the installed-machines section stamps its whole extent, materialises at most its
/// slice, and never summarises the remainder as a `+n` / `…more` continuation row.
#[test]
fn an_oversized_workshop_stamps_its_full_machine_count() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let json = project(&oversized_workshop(), &TreeWindows::unhosted());
    let (total, offset, rows) = container_of(&json, PROCESS_3D_PLAY_WORKSHOP_MACHINES);
    assert_eq!(total, 60, "the machines section stamps every installed machine: {json}");
    assert_eq!(offset, 0, "a first paint starts at zero");
    assert!(rows.len() <= 60, "the section materialises at most its slice: {json}");
    assert!(!json.contains(".more\""), "a windowed workshop has no continuation row: {json}");
    assert!(!json.contains(r#""label":"+"#), "a windowed workshop publishes no `+n` label: {json}");
}

/// ⚖️ LAW (b): a closed section states its extent and materialises nothing.
#[test]
fn a_closed_workshop_section_stamps_its_total_with_no_rows() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = window_view(PROCESS_3D_PLAY_WORKSHOP_MACHINES, Some(false), 0, 0);
    let json = project(&oversized_workshop(), &TreeWindows::for_body(&view, PROCESS_3D_PLAY_BODY_WORKSHOP));
    let (total, offset, rows) = container_of(&json, PROCESS_3D_PLAY_WORKSHOP_MACHINES);
    assert_eq!(total, 60, "a closed section still states its extent: {json}");
    assert_eq!(offset, 0);
    assert!(rows.is_empty(), "a closed section materialises nothing: {json}");
}

/// ⚖️ LAW (c): a host window request materialises exactly `[offset, offset + rows)`, keyed by the raw
/// canonical `"machine:{id}"` domain target id.
#[test]
fn a_workshop_window_request_materialises_exactly_its_slice() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = window_view(PROCESS_3D_PLAY_WORKSHOP_MACHINES, Some(true), 30, 5);
    let json = project(&oversized_workshop(), &TreeWindows::for_body(&view, PROCESS_3D_PLAY_BODY_WORKSHOP));
    let (total, offset, rows) = container_of(&json, PROCESS_3D_PLAY_WORKSHOP_MACHINES);
    assert_eq!(total, 60);
    assert_eq!(offset, 30, "the stamped offset is the requested one: {json}");
    let expected: Vec<String> = (30..35).map(|index| format!("machine:machine-{index:03}")).collect();
    assert_eq!(rows, expected, "exactly entries [30, 35) are materialised: {json}");
}

/// ⚖️ LAW (d): machine rows are domain pick targets — each declares its `granularity` and carries no
/// `Activate` binding of its own (its remove verb stays a row ACTION), while the tree carries exactly
/// one `interactionSelect`.
#[test]
fn workshop_machine_rows_declare_their_granularity_and_carry_no_activate_binding() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = window_view(PROCESS_3D_PLAY_WORKSHOP_MACHINES, Some(true), 0, 5);
    let json = project(&oversized_workshop(), &TreeWindows::for_body(&view, PROCESS_3D_PLAY_BODY_WORKSHOP));
    let projection: serde_json::Value = serde_json::from_str(&json).expect("workshop projection json");
    assert_eq!(projection["component"]["interactionDomain"].as_str(), Some(PROCESS3D_INTERACTION_DOMAIN), "{json}");
    assert_eq!(
        projection["bindings"].as_array().cloned().unwrap_or_default().iter().filter(|binding| binding["trigger"] == "activate").count(),
        1,
        "exactly one tree-level interactionSelect: {json}"
    );
    for section in projection["children"].as_array().cloned().unwrap_or_default() {
        if section["key"].as_str() != Some(PROCESS_3D_PLAY_WORKSHOP_MACHINES) {
            continue;
        }
        let rows = section["children"].as_array().cloned().unwrap_or_default();
        assert_eq!(rows.len(), 5, "the requested five rows: {json}");
        for row in rows {
            assert!(row["component"]["granularity"].as_str().is_some(), "a pick row declares its granularity: {row}");
            assert!(
                row["bindings"].as_array().cloned().unwrap_or_default().iter().all(|binding| binding["trigger"] != "activate"),
                "a pick row carries no activate binding of its own: {row}"
            );
        }
    }
}
//#endregion 🪟️WindowLaws

/// 🌐️ Machine rows show the active language's label and description; the same fixture reads English and German.
#[test]
fn installed_machines_render_their_localized_label_and_description() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut fixture = oversized_workshop();
    fixture.workshop.machines.truncate(2);
    fixture.workshop.machines[1].description = semio_s_artifact_process_process3d_model::snapshot::CatalogText::new("Second machine.", "Zweite Maschine.");
    let render_in = |locale| {
        let labels = semio_s_artifact_process_process3d_kit::editor::process3d::terminology::process3d_labels(&ViewModel::new(locale, semio_ui_locale::Terminology::Native));
        let node = render(&fixture, "[]", labels, &TreeWindows::unhosted()).expect("workshop renders");
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("workshop projection")
    };
    let english = render_in(semio_ui_locale::Locale::En);
    let german = render_in(semio_ui_locale::Locale::De);
    assert!(english.contains("Machine 1") && english.contains("Second machine."), "{english}");
    assert!(german.contains("Maschine 1") && german.contains("Zweite Maschine.") && !german.contains("Machine 1"), "{german}");
}
