extern crate semio_os_kernel as store;
use semio_s_artifact_process_process3d_harness as context;
use semio_s_artifact_process_process3d_panels::document::*;
use semio_s_artifact_process_process3d_kit::{PROCESS3D_GRANULARITY_OBJECT, PROCESS3D_INTERACTION_DOMAIN, PROCESS_3D_PLAY_APP_ID};
use semio_s_artifact_process_process3d_model::{snapshot::Process3dSnapshot, snapshot::ProcessStep};
use semio_s_artifact_process_process3d_inferences::tree::{PieceNode, PieceState};
use semio_plugin::TreeWindows;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_s_artifact_process_process3d_kit::{editor::process3d::terminology::process3d_measure_icon, editor::process3d::terminology::Process3dLabels};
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

#[semio_framework_async_macros::async_test]
async fn definition_binds_the_framework_document_tab_to_this_body_key() {
    let definition = definition();
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_ARTIFACT_ID);
    assert_eq!(definition.body_key.as_deref(), Some(PROCESS_3D_PLAY_BODY_ARTIFACT));
}

use semio_plugin::{TreeWindowRequest, ViewModel};
use semio_s_artifact_process_process3d_model::{snapshot::process_working_scene_to_snapshot, snapshot::ProcessMeasure, snapshot::ProcessWorkingScene, snapshot::Stock, snapshot::Workshop};

fn drill(id: &str, input: &str) -> ProcessStep {
    ProcessStep { id: id.into(), label: id.into(), input: input.into(), enabled: true, origin: None, measure: ProcessMeasure::Drill { radius: 0.01, depth: 0.02, pose: Default::default() } }
}

fn document(steps: Vec<ProcessStep>) -> Process3dSnapshot {
    process_working_scene_to_snapshot(&ProcessWorkingScene { stock: Stock::default(), steps }, Workshop::default())
}

fn chain() -> Process3dSnapshot {
    document(vec![drill("s1", "stock"), drill("s2", "s1#0"), drill("s3", "s2#0")])
}

fn detached(count: usize) -> Process3dSnapshot {
    document((0..count).map(|index| drill(&format!("step-{index:03}"), "ghost#0")).collect())
}

fn project(document: &Process3dSnapshot, windows: &TreeWindows<'_>) -> String {
    project_at(document, None, None, windows)
}

/// 🔎️ The projected body at the viewer's replay cursor `resolved_up_to` with `isolated` hiding every other piece.
fn project_at(document: &Process3dSnapshot, resolved_up_to: Option<usize>, isolated: Option<&str>, windows: &TreeWindows<'_>) -> String {
    let labels = semio_s_artifact_process_process3d_kit::editor::process3d::terminology::process3d_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let node = render(document, resolved_up_to, isolated, labels, windows, Some("timeline-document")).expect("document tree renders");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("document projection")
}

fn find(node: &serde_json::Value, key: &str) -> Option<serde_json::Value> {
    if node["key"].as_str() == Some(key) {
        return Some(node.clone());
    }
    node["children"].as_array().and_then(|children| children.iter().find_map(|child| find(child, key)))
}

fn keys(node: &serde_json::Value, into: &mut Vec<String>) {
    into.push(node["key"].as_str().unwrap_or_default().to_owned());
    node["children"].as_array().into_iter().flatten().for_each(|child| keys(child, into));
}

/// 🔎️ `(total, offset, row keys)` of one container, read off a projected body.
fn container_of(json: &str, key: &str) -> (u64, u64, Vec<String>) {
    let projection: serde_json::Value = serde_json::from_str(json).expect("document projection json");
    let node = find(&projection, key).unwrap_or_else(|| panic!("{key} is not in the rendered document: {json}"));
    let window = node["component"]["window"].as_object().unwrap_or_else(|| panic!("{key} stamps no window: {json}"));
    (
        window.get("total").and_then(serde_json::Value::as_u64).unwrap_or_default(),
        window.get("offset").and_then(serde_json::Value::as_u64).unwrap_or_default(),
        node["children"].as_array().cloned().unwrap_or_default().iter().map(|row| row["key"].as_str().unwrap_or_default().to_string()).collect(),
    )
}

fn window_view(node_key: &str, open: Option<bool>, offset: u32, rows: u32) -> ViewModel {
    ViewModel { tree_windows: vec![TreeWindowRequest { body_key: PROCESS_3D_PLAY_BODY_ARTIFACT.into(), node_key: node_key.into(), open, offset, rows }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
}

#[semio_framework_async_macros::async_test]
async fn document_panel_lists_one_nested_tree_and_no_flat_sections() {
    let mut app = context::app();
    let rendered = context::render(&mut app, PROCESS_3D_PLAY_BODY_ARTIFACT);
    assert!(rendered.contains(PROCESS_3D_PLAY_DOCUMENT_TREE), "{rendered}");
    assert!(!rendered.contains("process3d-play-document.stock") && !rendered.contains("process3d-play-document.steps"), "{rendered}");
}

/// 🌳️ A chain renders as nesting — a piece, its step, that step's output piece, the next step — never as a flat list.
#[semio_framework_async_macros::async_test]
async fn a_chain_nests_piece_step_piece_step() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let json = project(&chain(), &TreeWindows::unhosted());
    let projection: serde_json::Value = serde_json::from_str(&json).expect("projection");
    let tree = find(&projection, PROCESS_3D_PLAY_DOCUMENT_TREE).expect("tree section");
    let mut order = Vec::new();
    keys(&tree, &mut order);
    let at = |key: &str| order.iter().position(|candidate| candidate == key).unwrap_or_else(|| panic!("{key} missing in {order:?}"));
    assert!(at("stock") < at("s1") && at("s1") < at("s1#0") && at("s1#0") < at("s2") && at("s2") < at("s2#0") && at("s2#0") < at("s3") && at("s3") < at("s3#0"), "{order:?}");
    let s1 = find(&tree, "s1").expect("s1 row");
    assert!(find(&s1, "s2").is_some(), "s2 is nested below s1: {json}");
}

/// 🧷️ A step whose input does not exist is listed under the Detached section, not in the main tree.
#[semio_framework_async_macros::async_test]
async fn a_step_with_a_missing_input_lands_in_the_detached_section() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let json = project(&detached(3), &TreeWindows::unhosted());
    let (total, _, rows) = container_of(&json, PROCESS_3D_PLAY_DOCUMENT_DETACHED);
    assert_eq!(total, 3, "{json}");
    assert_eq!(rows, vec!["step-000", "step-001", "step-002"], "{json}");
}

/// ⚖️ An oversized detached section states its full extent and materialises at most its slice.
#[semio_framework_async_macros::async_test]
async fn an_oversized_section_stamps_its_total_and_never_a_remainder() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let json = project(&detached(180), &TreeWindows::unhosted());
    let (total, offset, rows) = container_of(&json, PROCESS_3D_PLAY_DOCUMENT_DETACHED);
    assert_eq!(total, 180, "{json}");
    assert_eq!(offset, 0);
    assert!(rows.len() <= 180);
    assert!(!json.contains(".more\"") && !json.contains(r#""label":"+"#), "a windowed tree has no continuation row");
}

#[semio_framework_async_macros::async_test]
async fn a_closed_section_stamps_its_total_with_no_rows() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = window_view(PROCESS_3D_PLAY_DOCUMENT_DETACHED, Some(false), 0, 0);
    let json = project(&detached(180), &TreeWindows::for_body(&view, PROCESS_3D_PLAY_BODY_ARTIFACT));
    let (total, offset, rows) = container_of(&json, PROCESS_3D_PLAY_DOCUMENT_DETACHED);
    assert_eq!((total, offset), (180, 0), "{json}");
    assert!(rows.is_empty(), "{json}");
}

#[semio_framework_async_macros::async_test]
async fn a_window_request_materialises_exactly_its_slice() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = window_view(PROCESS_3D_PLAY_DOCUMENT_DETACHED, Some(true), 100, 6);
    let json = project(&detached(180), &TreeWindows::for_body(&view, PROCESS_3D_PLAY_BODY_ARTIFACT));
    let (total, offset, rows) = container_of(&json, PROCESS_3D_PLAY_DOCUMENT_DETACHED);
    assert_eq!((total, offset), (180, 100), "{json}");
    assert_eq!(rows, (100..106).map(|index| format!("step-{index:03}")).collect::<Vec<_>>(), "{json}");
    assert!(json.contains("setStepEnabled") && json.contains("removeStep"), "step rows keep their enable and delete actions: {json}");
}

/// ⚖️ Every row of the tree - piece, step, attachment - is a `geometry` object target picked through the tree's ONE domain binding; step rows are draggable, and leaf pieces accept the drop that re-parents a step.
#[semio_framework_async_macros::async_test]
async fn every_row_is_an_object_target_picked_through_the_tree() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let json = project(&chain(), &TreeWindows::unhosted());
    let projection: serde_json::Value = serde_json::from_str(&json).expect("projection");
    assert_eq!(projection["component"]["interactionDomain"].as_str(), Some(PROCESS3D_INTERACTION_DOMAIN), "{json}");
    assert_eq!(projection["bindings"].as_array().cloned().unwrap_or_default().iter().filter(|binding| binding["trigger"] == "activate").count(), 1, "{json}");
    for key in ["stock", "s1", "s1#0", "s2", "s3", "s3#0"] {
        let row = find(&projection, key).unwrap_or_else(|| panic!("{key} missing: {json}"));
        assert_eq!(row["component"]["granularity"].as_str(), Some(PROCESS3D_GRANULARITY_OBJECT), "{row}");
        let bindings = row["bindings"].as_array().cloned().unwrap_or_default();
        assert!(!bindings.iter().any(|binding| binding["trigger"] == "activate"), "{row}");
    }
    let step = find(&projection, "s2").expect("s2");
    assert_eq!(step["component"]["draggable"].as_bool(), Some(true), "{step}");
    let encoded = step["component"]["dragData"][semio_s_artifact_process_process3d_kit::TREE_ROW_REORDER_MIME].as_str().expect("drag payload");
    let payload: serde_json::Value = serde_json::from_str(encoded).expect("drag payload JSON");
    assert_eq!((payload["documentId"].as_str(), payload["stepId"].as_str()), (Some("timeline-document"), Some("s2")));
    let leaf = find(&projection, "s3#0").expect("leaf");
    assert!(leaf["bindings"].as_array().unwrap().iter().any(|binding| binding["trigger"] == "drop"), "a leaf piece is a drop target: {leaf}");
    let consumed = find(&projection, "s1#0").expect("consumed piece");
    assert!(!consumed["bindings"].as_array().cloned().unwrap_or_default().iter().any(|binding| binding["trigger"] == "drop"), "a consumed piece is not: {consumed}");
}

/// 🖱️ Piece and step menus retain navigation while machine work starts from the catalogue.
#[semio_framework_async_macros::async_test]
async fn row_menus_carry_the_verbs_of_their_kind() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let json = project(&chain(), &TreeWindows::unhosted());
    let projection: serde_json::Value = serde_json::from_str(&json).expect("projection");
    let expected: serde_json::Value = serde_json::from_str(include_str!("🧫️menus.json")).expect("menu contract");
    let text = |key: &str| find(&projection, key).map(|row| row["component"].to_string()).unwrap_or_else(|| panic!("{key} missing"));
    for (row, present, absent) in [(text("s3#0"), "leafPresent", "leafAbsent"), (text("s2"), "stepPresent", "stepAbsent")] {
        for verb in expected[present].as_array().unwrap() { assert!(row.contains(verb.as_str().unwrap()), "{verb}: {row}"); }
        for verb in expected[absent].as_array().unwrap() { assert!(!row.contains(verb.as_str().unwrap()), "{verb}: {row}"); }
    }
    let consumed = text("s1#0");
    assert!(consumed.contains("selectPiece") && !consumed.contains("isolatePiece"), "{consumed}");
}

/// 🏭️ Every installed machine capability has one exact contextual placement address.
#[semio_framework_async_macros::async_test]
async fn placement_menu_addresses_installed_capabilities() {
    use semio_s_artifact_process_process3d_model::snapshot::{Capability, CapabilityDuration, CapabilityParameter, CatalogText, MeasureRecipe, ParameterUnit, WorkshopMachine};
    let parameter = |id: &str, value| CapabilityParameter { id: id.into(), label: CatalogText::new(id, id), value, unit: ParameterUnit::Length, min: 0.001, max: 1.0, step: 0.001 };
    let capability = Capability { id: "cut".into(), label: CatalogText::new("Cut", "Schnitt"), description: CatalogText::new("Cut", "Schnitt"), icon_id: "scissors".into(), recipe: MeasureRecipe::BladeCut { kerf: "kerf".into(), length: "length".into(), depth: "depth".into() }, parameters: vec![parameter("kerf", 0.003), parameter("length", 0.3), parameter("depth", 0.05)], rules: Vec::new(), duration: CapabilityDuration { setup_seconds: 30.0, seconds_per_cubic_meter: 1000.0 } };
    let machine = WorkshopMachine { id: "saw".into(), label: CatalogText::new("Saw", "Säge"), description: CatalogText::new("Saw", "Säge"), icon_id: "scissors".into(), catalog_id: None, capabilities: vec![capability] };
    let mut other = machine.clone();
    other.id = "router".into();
    let mut doc = document(Vec::new());
    doc.workshop.machines = vec![machine, other];
    let expected: serde_json::Value = serde_json::from_str(include_str!("🧫️menus.json")).expect("menu contract");
    let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let rows = capability_menu_items(&doc, &view, Some("stock"));
    let actual: Vec<serde_json::Value> = rows.iter().flat_map(|machine| machine.children.iter().flatten()).map(|row| {
        assert_eq!(row.action.as_deref(), Some("placeCapability"));
        let args = serde_json::to_value(row.args.as_ref().unwrap()).expect("arguments");
        serde_json::json!([args["machineId"], args["capabilityId"], args["pieceId"]])
    }).collect();
    assert_eq!(serde_json::Value::Array(actual), expected["installedCapabilities"]);
    let registry = semio_plugin::AppActionRegistry::from_definition(&semio_s_artifact_process_process3d_editor::create_process3d_app());
    let menu = context_menu_items(&registry, &view, &doc, None, &["stock".into()], &["other".into()]);
    let capability = menu.iter().find(|row| row.id == "place-capability").unwrap().children.as_ref().unwrap()[0].children.as_ref().unwrap()[0].args.as_ref().unwrap();
    assert_eq!(capability.get("pieceId").and_then(|value| value.as_str()), Some("stock"));
    let mut shared = doc.clone();
    let mut second_saw = shared.workshop.machines[0].clone();
    second_saw.id = "second-saw".into();
    shared.workshop.machines.push(second_saw);
    let rows = capability_menu_items(&shared, &view, None);
    let args = rows.last().unwrap().children.as_ref().unwrap()[0].args.as_ref().unwrap();
    assert_eq!(args.get("machineId").and_then(|value| value.as_str()), Some("second-saw"));
    assert_eq!(args.get("capabilityId").and_then(|value| value.as_str()), Some("cut"));
    let german = ViewModel::new(semio_ui_locale::Locale::De, semio_ui_locale::Terminology::Native);
    assert_eq!(capability_menu_items(&doc, &german, None)[0].label.as_deref(), Some("Säge"));
    let mut blocked = doc.clone();
    blocked.workshop.machines[0].capabilities[0].parameters[0].value = 100.0;
    let rows = capability_menu_items(&blocked, &german, None);
    let row = &rows[0].children.as_ref().unwrap()[0];
    assert_eq!(row.disabled, Some(true));
    assert!(row.reason.as_deref().is_some_and(|reason| !reason.is_empty()));
    let mut empty = doc.clone();
    empty.workshop.machines.clear();
    assert!(capability_menu_items(&empty, &view, None).is_empty());
}

/// 🏝️ While a piece is isolated its menus offer Show all.
#[semio_framework_async_macros::async_test]
async fn an_isolated_view_offers_show_all() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    assert!(!project_at(&chain(), None, None, &TreeWindows::unhosted()).contains("showAllPieces"));
    assert!(project_at(&chain(), None, Some("s3#0"), &TreeWindows::unhosted()).contains("showAllPieces"));
}

/// ⏱️ Steps at or past the VIEWER's replay cursor render pending - the cursor is config, never document state.
#[semio_framework_async_macros::async_test]
async fn steps_past_the_viewers_cursor_render_pending() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture = chain();
    let pending = |cursor| project_at(&fixture, cursor, None, &TreeWindows::unhosted()).matches("\"description\":\"pending\"").count();
    assert_eq!(pending(None), 0, "an unset cursor resolves every step");
    assert!(pending(Some(1)) >= 2, "steps past the cursor are pending");
    assert_eq!(pending(Some(9)), 0, "a cursor past the timeline clamps to its end");
}

/// 🌳️ Language-agnostic cases: a document's rows, in the order of the nested tree — the same ids the viewport picks.
#[semio_framework_async_macros::async_test]
async fn tree_rows_follow_the_shared_cases() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/process-tree-ui.json")).expect("cases");
    for case in cases["rows"].as_array().expect("rows") {
        let steps = cases["documents"][case["document"].as_str().expect("document")].as_array().expect("steps").iter().map(|step| drill(step["id"].as_str().unwrap(), step["input"].as_str().unwrap())).collect();
        let snapshot = document(steps);
        let expected: Vec<String> = case["ids"].as_array().expect("ids").iter().map(|id| id.as_str().unwrap().to_owned()).collect();
        let cursor = case["cursor"].as_u64().map_or(snapshot.step_payloads.len(), |cursor| cursor as usize);
        let tree = structural_tree(&snapshot, cursor);
        assert_eq!(row_ids(&tree), expected, "{case}");
        let pending: Vec<&str> = expected.iter().map(String::as_str).filter(|id| piece_pending(&tree.root, id)).collect();
        assert_eq!(pending, case["pending"].as_array().expect("pending").iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>(), "{case}");
    }
}

fn piece_pending(piece: &PieceNode, id: &str) -> bool {
    (piece.id == id && piece.state == PieceState::Pending) || piece.step.as_ref().is_some_and(|step| step.outputs.iter().any(|output| piece_pending(output, id)))
}

/// ⏳️ A pending piece is dimmed, says so, and offers no verb: nothing can be selected, cut, drilled, attached or isolated before it exists.
#[semio_framework_async_macros::async_test]
async fn a_pending_piece_offers_no_menu_and_the_missing_input_section_is_labelled() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let projection: serde_json::Value = serde_json::from_str(&project_at(&chain(), Some(1), None, &TreeWindows::unhosted())).expect("projection");
    let mut pending_node = find(&projection, "s2#0").expect("a pending piece nests under its pending producer").clone();
    pending_node["children"] = serde_json::json!([]);
    let pending = pending_node.to_string();
    assert!(pending.contains("\"description\":\"pending\"") && !pending.contains("cutPiece") && !pending.contains("selectPiece") && !pending.contains("isolatePiece"), "{pending}");
    let detached = serde_json::from_str::<serde_json::Value>(&project(&detached(1), &TreeWindows::unhosted())).expect("projection");
    assert!(find(&detached, PROCESS_3D_PLAY_DOCUMENT_DETACHED).expect("section").to_string().contains("Missing input"));
}
