extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
use semio_s_artifact_cad_cad_panels::document::*;
use semio_s_artifact_cad_cad_modes as edit;
use semio_s_artifact_cad_cad_kit::{editor::cad::terminology::object_name, editor::cad::terminology::typology_label, editor::cad::terminology::node_name, editor::cad::terminology::CadLabels};
use semio_s_artifact_cad_cad_kit::{cad_action, cad_tree_item, cad_tree_item_static, ui_label, ui_value_bool, ui_value_list, ui_value_map, ui_value_text, CadPlayRuntime, CadPlayView, CAD_INTERACTION_DOMAIN, CAD_PLAY_CONTROLLER_ID};
use semio_s_artifact_cad_cad_model::geometry::CadObject;
use semio_s_artifact_cad_cad_inferences::{CAD_MODEL_DEFINITION_BUILDING, CAD_MODEL_DEFINITION_ENERGY, CAD_MODEL_DEFINITION_SHAPE, CAD_MODEL_DEFINITION_STRUCTURE_CLASSIC};
use semio_s_artifact_cad_cad_model::{snapshot::CadPaneId, snapshot::CadReference, snapshot::CadSnapshot};
use semio_plugin::plugin_app_close_prelude::{BuiltNode, RowActionPlacement};
use semio_plugin::{Buildable, HasBase};
use semio_plugin::row_action;
use semio_plugin::row_target;
use semio_plugin::tree_window_indexed_item;
use semio_ui_locale::LabelText;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiFixedList;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_ui_contract as ui;
use semio_s_artifact_cad_cad_config::CadConfig;
use semio_s_artifact_cad_cad_editor::forest_working_scene;
use semio_s_artifact_cad_cad_kit::editor::cad::terminology::cad_labels;
use crate::context::*;
use semio_s_artifact_cad_cad_kit::{make_object_for_typology};
use semio_s_artifact_cad_cad_editor::CadPlayApp;
use semio_s_artifact_cad_cad_model::geometry::CadPrimitiveSlot;
use semio_s_artifact_cad_cad_inferences::{default_document, forest_play_scene};
use semio_s_artifact_cad_cad_model::{snapshot::CadNode};
use semio_plugin::ArtifactView;
use semio_ui_locale::Locale;
use semio_plugin::TreeWindowRequest;
use semio_plugin::ViewModel;
use semio_plugin::INTERACTION_SELECT_ACTION_ID;

//#region 🧪️Harness
/// 🪟️ A host view state whose first-paint budget is wide enough that every container materialises
/// its whole list — the laws below that are about content, not about windowing, read this.
fn wide_view_state(locale: Locale) -> ViewModel {
    ViewModel { locale, tree_viewport_rows: Some(1024), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
}

/// 🪟️ One host window request against this panel's body.
fn request(node_key: &str, open: Option<bool>, offset: u32, rows: u32) -> TreeWindowRequest {
    TreeWindowRequest { body_key: CAD_PLAY_BODY_ARTIFACT.into(), node_key: node_key.into(), open, offset, rows }
}

fn windowed(requests: Vec<TreeWindowRequest>) -> ViewModel {
    ViewModel { tree_windows: requests, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
}

fn child<'a>(parent: &'a BuiltNode, key: &str) -> &'a BuiltNode {
    parent.children.iter().find(|child| child.key.as_str() == key).unwrap_or_else(|| panic!("child {key} of {}", parent.key))
}

/// 🪟️ The `TreeWindow` a section or item stamped — every container the builder emits carries one
/// whenever it has entries, so the host always learns the full extent.
fn window_of(node: &BuiltNode) -> ui::TreeWindow {
    match &node.component {
        semio_plugin::Component::TreeSection(props) => props.window.unwrap_or_else(|| panic!("section {} stamps a window", node.key)),
        semio_plugin::Component::TreeItem(props) => props.window.unwrap_or_else(|| panic!("item {} stamps a window", node.key)),
        _ => panic!("{} is not a windowed container", node.key),
    }
}

fn row_keys(container: &BuiltNode) -> Vec<&str> {
    container.children.iter().map(|row| row.key.as_str()).collect()
}

#[semio_framework_async_macros::async_test]
async fn artifact_projects_app_owned_selection_on_the_exact_row() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("selection.json")).unwrap();
    let view_state = wide_view_state(Locale::En);
    for case in fixture["cases"].as_array().unwrap() {
        let mut scene = forest_play_scene();
        scene.layers = fixture["layers"].as_array().unwrap().iter().map(|row| {
            semio_s_artifact_cad_cad_model::snapshot::CadLayer { id: row["id"].as_str().unwrap().into(), name: row["name"].as_str().unwrap().into(), ..Default::default() }
        }).collect();
        scene.construction_planes = fixture["planes"].as_array().unwrap().iter().map(|row| {
            semio_s_artifact_cad_cad_model::snapshot::CadConstructionPlane {
                id: row["id"].as_str().unwrap().into(), label: row["label"].as_str().unwrap().into(),
                origin: [0.0, 0.0, 0.0], x_axis: [1.0, 0.0, 0.0], y_axis: [0.0, 1.0, 0.0], layer: String::new(),
            }
        }).collect();
        let runtime = CadPlayRuntime { selected_node_ids: serde_json::from_value(case["nodeIds"].clone()).unwrap(), ..CadPlayRuntime::default() };
        let tree = build_document_tree(&view(scene, runtime), cad_labels(&view_state), &TreeWindows::for_body(&view_state, CAD_PLAY_BODY_ARTIFACT)).expect("document tree");
        let selected: Vec<&str> = tree.children.iter().flat_map(|section| section.children.iter()).filter_map(|row| match &row.component {
            ui::Component::TreeItem(props) if props.selected == Some(true) => Some(row.key.as_str()),
            _ => None,
        }).collect();
        assert_eq!(serde_json::json!(selected), case["selectedRows"]);
    }
}

fn tree_of(scene: CadSnapshot, view_state: &ViewModel) -> BuiltNode {
    build_document_tree(&view(scene, CadPlayRuntime::default()), cad_labels(view_state), &TreeWindows::for_body(view_state, CAD_PLAY_BODY_ARTIFACT)).expect("document tree")
}

fn snapshot_json(node: BuiltNode) -> String {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(node)).expect("fixture projection")
}

/// 🌲️ The forest document with `extra` synthetic nodes appended — an oversized container whose
/// entry count this crate owns outright.
fn oversized_scene(extra: usize) -> CadSnapshot {
    let mut scene = forest_play_scene();
    for index in 0..extra {
        scene.nodes.push(CadNode { id: format!("node-bulk-{index}"), label: format!("Bulk {index}"), kind: "group".into() });
    }
    scene
}
//#endregion 🧪️Harness

#[semio_framework_async_macros::async_test]
async fn document_lists_nodes() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let app = CadPlayApp::default();
    let scene = forest_play_scene();
    let history = empty_history();
    let doc = ArtifactView::new(&scene, &history);
    let node = render_direct(&app, CAD_PLAY_BODY_ARTIFACT, &doc, &CadConfig::default(), &wide_view_state(Locale::En)).expect("CAD UI assembly");
    let json = snapshot_json(node);
    assert!(json.contains("cad-node:node-root"), "{json}");
    assert!(json.contains("Concrete Forest Left"));
}

/// 🎯️ LAW: a node row names its entity and selects through one `setNodeSelection` activation carrying its id — no bound action.
#[semio_framework_async_macros::async_test]
async fn a_node_row_names_its_selection_verb_over_one_target() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let scene = forest_play_scene();
    let node = scene.nodes.first().expect("a forest node").clone();
    let row = node_tree_item(&node, 0, cad_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native))).expect("the node row is admitted");
    let semio_plugin::Component::TreeItem(props) = &row.component else { panic!("a node row is a tree item") };
    let target = props.target.as_ref().expect("the node row carries one target");
    assert_eq!(target.activation.as_ref().map(|activation| activation.as_str()), Some("setNodeSelection"));
    assert!(props.row_actions.iter().next().is_none(), "a node row holds no row action");
    assert!(row.bindings.iter().next().is_none(), "a node row binds no action of its own");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(row)).expect("the node row retires");
}

/// 🌳️ LAW: the artifact panel is the entity tree only — no action-bound row constructors, buttons or controls.
#[test]
fn the_artifact_panel_source_holds_no_action_bound_constructors() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let source = include_str!("../../🦀️.rs");
    for forbidden in ["tree_item_with_action", "activation_target(", "cad_tree_item(", "cad_action(", "button(", "toggle(", "checkbox("] {
        assert!(!source.contains(forbidden), "the artifact panel must not use {forbidden}");
    }
}

/// 🪆️ Every pane's objects come from its composed child's local owner, row ids are the raw object
/// ids the `"cad"` domain (which the tree is bound to) marks selection by, and each pane section
/// stamps the pane's FULL object count as its `window.total` — the host's scrollbar spans the whole
/// document even when only the visible slice was materialised.
#[semio_framework_async_macros::async_test]
async fn document_lists_every_pane_object_bound_to_the_cad_domain() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let view_state = wide_view_state(Locale::En);
    let tree = tree_of(forest_play_scene(), &view_state);
    let semio_plugin::Component::Tree(props) = &tree.component else { panic!("panel tree") };
    assert_eq!(props.interaction_domain.as_ref().map(|domain| domain.as_str()), Some(CAD_INTERACTION_DOMAIN));
    let panes: [(&str, &[CadObject]); 4] =
        [("shape", &working.objects), ("building", &working.building_objects), ("energy", &working.energy_objects), ("structure-classic", &working.structure_classic_objects)];
    let mut listed = 0;
    for (suffix, objects) in panes {
        let section = child(&tree, &format!("cad-play-document.{suffix}"));
        let window = window_of(section);
        assert_eq!(window.total as usize, objects.len(), "pane {suffix} reports its full object count");
        assert_eq!(window.offset, 0, "pane {suffix} starts at the top without a host request");
        let rows = row_keys(section);
        assert!(rows.len() <= objects.len(), "pane {suffix} never materialises more than it has: {rows:?}");
        assert!(rows.iter().all(|key| objects.iter().any(|object| object.id == **key)), "object rows use raw domain ids: {rows:?}");
        listed += rows.len();
    }
    assert!(listed > 0, "a wide viewport lists objects");
    let json = snapshot_json(tree);
    assert!(json.contains("interactionSelect"), "rows pick through the framework domain");
    assert!(!json.contains(".more"), "no continuation row survives virtualisation: {json}");
}

/// 🪟️ Law (a): an oversized container stamps `window.total == entries.len()` and materialises at
/// most the slice the window names — never a `+N` row, never a truncation the host cannot see past.
#[semio_framework_async_macros::async_test]
async fn an_oversized_document_stamps_the_full_total_and_materialises_only_its_slice() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let scene = oversized_scene(300);
    let nodes = scene.nodes.len();
    assert!(nodes > ui::UI_BUILT_CHILDREN_MAX, "this law needs a container past one built page, found {nodes}");
    let tree = tree_of(scene, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let section = child(&tree, "cad-play-document.nodes");
    let window = window_of(section);
    assert_eq!(window.total as usize, nodes, "the section reports every node it logically holds");
    assert!(section.children.len() <= ui::UI_BUILT_CHILDREN_MAX, "a built node fans out at most one host child list: {}", section.children.len());
    assert!(section.children.len() < nodes, "the first paint materialises a window, not the document");
    let json = snapshot_json(tree);
    assert!(!json.contains(".more"), "no continuation key survives: {json}");
    assert!(!json.contains("\"+"), "no `+N` label survives: {json}");
}

/// 🪟️ Law (b): a container the host closed stamps its total and materialises zero children — the
/// row is expandable, its children simply were never built.
#[semio_framework_async_macros::async_test]
async fn a_closed_container_stamps_its_total_without_children() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let view_state = windowed(vec![request("cad-play-document.shape", Some(false), 0, 32)]);
    let tree = tree_of(forest_play_scene(), &view_state);
    let shape = child(&tree, "cad-play-document.shape");
    assert_eq!(window_of(shape).total as usize, working.objects.len(), "a closed section still reports its extent");
    assert!(shape.children.is_empty(), "a closed section builds no rows: {:?}", row_keys(shape));
    let references = child(&tree, &format!("cad-play-document.references.{CAD_MODEL_DEFINITION_SHAPE}"));
    assert!(references.children.is_empty(), "an author-collapsed section builds no rows: {:?}", row_keys(references));
    snapshot_json(tree);
}

/// 🪟️ Law (c): a `TreeWindowRequest{offset, rows}` materialises exactly entries `[offset, offset +
/// rows)`, keyed by the raw domain id.
#[semio_framework_async_macros::async_test]
async fn a_window_request_materialises_exactly_its_slice_keyed_by_the_raw_id() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let objects = &working.structure_classic_objects;
    assert!(objects.len() >= 4, "this law needs a pane with a few objects, found {}", objects.len());
    let offset = 2u32;
    let rows = 2u32;
    let view_state = windowed(vec![request("cad-play-document.structure-classic", Some(true), offset, rows)]);
    let tree = tree_of(forest_play_scene(), &view_state);
    let section = child(&tree, "cad-play-document.structure-classic");
    let window = window_of(section);
    assert_eq!(window.total as usize, objects.len());
    assert_eq!(window.offset, offset, "the stamped offset is the one the host asked for");
    let expected: Vec<&str> = objects[offset as usize..(offset + rows) as usize].iter().map(|object| object.id.as_str()).collect();
    assert_eq!(row_keys(section), expected, "exactly the requested slice, in document order");
    snapshot_json(tree);
}

/// 🕹️ Law (d): a domain pick row carries `granularity` and NO binding of its own; the one
/// `interactionSelect` lives on the tree root, so a pane of objects costs a single argument map.
#[semio_framework_async_macros::async_test]
async fn object_rows_are_domain_picks_without_a_row_binding() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view_state = wide_view_state(Locale::En);
    let tree = tree_of(forest_play_scene(), &view_state);
    let activates = tree.bindings.iter().filter(|binding| binding.action.name.as_str() == INTERACTION_SELECT_ACTION_ID).count();
    assert_eq!(activates, 1, "the tree root carries exactly one interactionSelect binding");
    let section = child(&tree, "cad-play-document.shape");
    let row = section.children.iter().next().expect("the shape pane lists objects");
    assert!(row.bindings.is_empty(), "a pick row binds nothing of its own, found {}", row.bindings.len());
    let semio_plugin::Component::TreeItem(props) = &row.component else { panic!("object row is a tree item") };
    assert_eq!(props.granularity.as_ref().map(|granularity| granularity.as_str()), Some(edit::CAD_WORLD_PICK_GRANULARITY), "the row names the domain granularity it picks at");
    snapshot_json(tree);
}

/// 🧾️ Every node record one body spends — the tree root, every section, every object group and every
/// leaf row counts once, exactly as `SurfaceReconcileLimits::max_nodes` counts them.
fn node_records(node: &BuiltNode) -> usize {
    1 + node.children.iter().map(node_records).sum::<usize>()
}

/// 🔑️ Every node key in one body. A windowed container is addressed by its authored key, so two
/// containers (or two rows) sharing one key inside a body make the host's `TreeWindowRequest`
/// ambiguous — the SDK refuses it.
fn node_keys(node: &BuiltNode, keys: &mut Vec<String>) {
    keys.push(node.key.as_str().to_string());
    for child in node.children.iter() {
        node_keys(child, keys);
    }
}

/// 🧾️ The whole-document law: the nodes container alone holds more entries than a whole
/// `UI_DOCUMENT_NODES` arena, AND all nine sections plus every object group are open at once, each
/// asking for far more rows than the arena could hold. Per-container clamps do not save this body —
/// only the SDK's body-wide node ledger does. Every non-empty container must still stamp its FULL
/// total, the whole body must reconcile inside `UI_DOCUMENT_NODES` records, and no container may be
/// closed off with a `+N`.
#[semio_framework_async_macros::async_test]
async fn a_whole_open_document_stamps_every_total_and_stays_inside_the_body_node_ceiling() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let working = forest_working_scene();
    let scene = oversized_scene(300);
    let nodes = scene.nodes.len();
    assert!(nodes > ui::UI_DOCUMENT_NODES, "one container must hold more than the whole node arena, found {nodes}");
    let panes: [(&str, &[CadObject]); 4] =
        [("shape", &working.objects), ("building", &working.building_objects), ("energy", &working.energy_objects), ("structure-classic", &working.structure_classic_objects)];

    let mut requests = vec![request("cad-play-document.nodes", Some(true), 0, 512)];
    for (suffix, objects) in panes {
        requests.push(request(&format!("cad-play-document.{suffix}"), Some(true), 0, 512));
        requests.extend(objects.iter().map(|object| request(&format!("cad-play-document.{suffix}{}{}", ui::TREE_WINDOW_PATH_SEPARATOR, object.id), Some(true), 0, 512)));
    }
    for model_definition_id in [CAD_MODEL_DEFINITION_SHAPE, CAD_MODEL_DEFINITION_BUILDING, CAD_MODEL_DEFINITION_ENERGY, CAD_MODEL_DEFINITION_STRUCTURE_CLASSIC] {
        requests.push(request(&format!("cad-play-document.references.{model_definition_id}"), Some(true), 0, 512));
    }
    let tree = tree_of(scene, &windowed(requests));

    assert_eq!(window_of(child(&tree, "cad-play-document.nodes")).total as usize, nodes, "the nodes section stamps its FULL total however few rows it could afford");
    for (suffix, objects) in panes {
        let section = child(&tree, &format!("cad-play-document.{suffix}"));
        assert_eq!(window_of(section).total as usize, objects.len(), "pane {suffix} stamps its FULL total");
    }

    let records = node_records(&tree);

    let mut keys = Vec::new();
    node_keys(&tree, &mut keys);
    let mut unique = keys.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), keys.len(), "every node key in this body is unique ({} of {} distinct)", unique.len(), keys.len());
    assert!(records <= ui::UI_DOCUMENT_NODES, "the whole open document must reconcile inside one surface arena, spent {records} of {}", ui::UI_DOCUMENT_NODES);
    let json = snapshot_json(tree);
    assert!(!json.contains(".more"), "no continuation row closes an exhausted container: {json}");
    assert!(!json.contains("\"+"), "and no `+N` label either: {json}");
}

#[semio_framework_async_macros::async_test]
async fn generated_object_names_resolve_per_viewer_language() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let axes = |locale| Some((semio_ui_locale::Terminology::Native, locale));
    let mut object = make_object_for_typology("building.building.beam", 1, CadPaneId::Shape);
    assert_eq!(object_name(&object, axes(semio_ui_locale::Locale::En)), "Beam 2");
    assert_eq!(object_name(&object, axes(semio_ui_locale::Locale::De)), "Träger 2");
    object.label = semio_s_artifact_cad_cad_model::geometry::CadObjectName::Interaction { interaction_id: "building.building.placeBeam".into(), ordinal: 3, part: None };
    assert_eq!(object_name(&object, axes(semio_ui_locale::Locale::En)), "Place Beam 3");
    assert_eq!(object_name(&object, axes(semio_ui_locale::Locale::De)), "Träger platzieren 3");
    assert_eq!(object_name(&object, None), "building.building.placeBeam 3", "without a view context the key is shown, in no language");
    object.label = semio_s_artifact_cad_cad_model::geometry::CadObjectName::literal("U2");
    assert_eq!(object_name(&object, axes(semio_ui_locale::Locale::De)), "U2");
}

#[semio_framework_async_macros::async_test]
async fn object_tree_item_shows_name_with_kind_as_secondary_label() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut object = make_object_for_typology("building.building.beam", 0, CadPaneId::Shape);
    object.label = semio_s_artifact_cad_cad_model::geometry::CadObjectName::literal("U2");
    let windows = TreeWindows::unhosted();
    let labels = cad_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let item = object_tree_item(&windows, "shape", &object, None, labels, None).expect("object tree item");
    let semio_plugin::Component::TreeItem(props) = &item.component else {
        panic!("expected tree item");
    };
    assert_eq!(props.label.0.as_str(), "U2");
    assert_eq!(props.description.as_ref().map(|text| text.as_str()), Some("Beam"));

    let de_view = ViewModel { locale: Locale::De, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let de_labels = cad_labels(&de_view);
    let de_windows = TreeWindows::unhosted();
    let de_item = object_tree_item(&de_windows, "shape", &object, None, de_labels, Some((semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De))).expect("German object tree item");
    let semio_plugin::Component::TreeItem(props) = &de_item.component else {
        panic!("expected German tree item");
    };
    assert_eq!(props.description.as_ref().map(|text| text.as_str()), Some("Träger"));
}

/// 🪟️ An object row is an author-collapsed container: it always publishes how many primitives it
/// holds, and it builds them only once the host opens it — law (b) at item level.
#[semio_framework_async_macros::async_test]
async fn object_tree_item_streams_its_primitive_children_on_expand() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut object = make_object_for_typology("spatial.shape.primitive.box", 0, CadPaneId::Shape);
    object.primitives = vec![CadPrimitiveSlot { slot: "solid".into(), primitive_id: "solid-1".into(), kind: "solid".into() }];
    let labels = cad_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let collapsed = object_tree_item(&TreeWindows::unhosted(), "shape", &object, None, labels, None).expect("collapsed object row");
    assert_eq!(collapsed.key.as_str(), object.id.as_str(), "object rows are keyed by the raw domain id");
    assert_eq!(window_of(&collapsed).total, 1, "a collapsed object row still reports its primitive count");
    assert!(collapsed.children.is_empty(), "a collapsed object row builds no primitive rows: {:?}", row_keys(&collapsed));

    let view_state = windowed(vec![request(object.id.as_str(), Some(true), 0, 8)]);
    let opened = object_tree_item(&TreeWindows::for_body(&view_state, CAD_PLAY_BODY_ARTIFACT), "shape", &object, None, labels, None).expect("opened object row");
    assert_eq!(window_of(&opened).total, 1);
    let json = snapshot_json(opened);
    assert!(json.contains("cad-primitive:"), "{json}");
}

#[semio_framework_async_macros::async_test]
async fn artifact_projects_owned_brep_topology() {
    use semio_framework_value::retirement::arc_custody::ArcLease;
    use semio_s_artifact_cad_cad_model::geometry::CadGeometry;
    use semio_s_artifact_stdio_semio_brep::schema::snapshot::{
        BrepCoedge, BrepEdge, BrepFace, BrepLoop, BrepLoopEdge, BrepShell, BrepShellFace,
        BrepSolid, BrepSolidShell, BrepVertex, SemioBrepSnapshot,
    };
    use serde_json::Value;

    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: Value = serde_json::from_str(include_str!("topology.json")).unwrap();
    let read = |key: &str| fixture["entities"][key].as_array().unwrap().iter();
    fn text(value: &Value) -> String { value.as_str().unwrap().into() }
    let topology = SemioBrepSnapshot {
        solids: read("solids").map(|v| BrepSolid { id: text(&v[0]), shells: v[1].as_array().unwrap().iter().map(|r| BrepSolidShell { shell: text(&r[0]), is_void: r[1].as_bool().unwrap() }).collect() }).collect(),
        shells: read("shells").map(|v| BrepShell { id: text(&v[0]), faces: v[1].as_array().unwrap().iter().map(|r| BrepShellFace { face: text(&r[0]), orientation: r[1].as_bool().unwrap() }).collect() }).collect(),
        faces: read("faces").map(|v| BrepFace { id: text(&v[0]), outer_loop: text(&v[1]), inner_loops: v[2].as_array().unwrap().iter().map(text).collect(), ..Default::default() }).collect(),
        loops: read("loops").map(|v| BrepLoop { id: text(&v[0]), edges: v[1].as_array().unwrap().iter().map(|r| BrepLoopEdge { edge: text(&r[0]), orientation: r[1].as_bool().unwrap() }).collect() }).collect(),
        coedges: read("coedges").map(|v| BrepCoedge { id: text(&v[0]), edge: text(&v[1]), forward: v[2].as_bool().unwrap(), loop_id: text(&v[3]), next: text(&v[4]), prev: text(&v[5]), ..Default::default() }).collect(),
        edges: read("edges").map(|v| BrepEdge { id: text(&v[0]), start_vertex: text(&v[1]), end_vertex: text(&v[2]), ..Default::default() }).collect(),
        vertices: read("vertices").map(|v| BrepVertex { id: text(v), ..Default::default() }).collect(),
        ..Default::default()
    };
    let mut object = make_object_for_typology("spatial.shape.primitive.box", 0, CadPaneId::Shape);
    object.id = text(&fixture["object"]);
    let handle = text(&fixture["handle"]);
    object.solid_handle = Some(handle.clone());
    object.visible = true;
    object.locked = false;
    object.primitives.clear();
    let mesh = semio_plugin::MeshData {
        positions: fixture["positions"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect(),
        component_references: semio_framework_value::FromValue::from_value(
            semio_framework_value::DslValue::object(fixture["labels"].as_object().unwrap().iter().map(|(kind, values)| {
                let labels = values.as_array().unwrap().iter().map(|value| semio_framework_value::DslValue::String(text(value))).collect();
                (kind.clone(), semio_framework_value::DslValue::Array(labels))
            })),
        ).unwrap(),
        ..Default::default()
    };
    let mut geometry = CadGeometry::default();
    geometry.owned_breps.insert(handle.clone(), ArcLease::new(std::sync::Arc::new(topology)));
    geometry.owned_meshes.insert(handle, ArcLease::new(std::sync::Arc::new(mesh)));

    let build = |view: &ViewModel, object: &CadObject| object_tree_item(
        &TreeWindows::for_body(view, CAD_PLAY_BODY_ARTIFACT), "shape", object, Some(&geometry), cad_labels(view),
        Some((semio_ui_locale::Terminology::Native, view.locale)),
    ).expect("owned B-rep admits a bounded tree");
    let mut view = windowed(Vec::new());
    let collapsed = build(&view, &object);
    assert_eq!(window_of(&collapsed).total, 1);
    assert!(collapsed.children.is_empty());
    let sep = ui::TREE_WINDOW_PATH_SEPARATOR;
    let base = object.id.as_str();
    let brep = format!("{base}{sep}brep");
    let solids = format!("{brep}{sep}solids");
    let mut opens = vec![base.to_owned(), brep.clone(), solids.clone(), format!("{brep}{sep}faces"), format!("{brep}{sep}vertices"), format!("{brep}{sep}coedges"), format!("{brep}{sep}coedges{sep}entity-9")];
    let mut path = format!("{solids}{sep}entity-12");
    for _ in 0..5 {
        opens.push(path.clone());
        path.push_str(&format!("{sep}use-0"));
    }
    view.tree_windows = opens.iter().map(|p| request(p, Some(true), 0, 7)).collect();
    view.tree_windows.push(request(&format!("{brep}{sep}edges"), Some(true), 1, 1));
    let tree = build(&view, &object);
    let branch = child(&tree, "brep");
    let keys: Vec<String> = serde_json::from_value(fixture["expect"]["groups"].clone()).unwrap();
    assert_eq!(row_keys(branch), keys);
    let props = |node: &BuiltNode| match &node.component {
        ui::Component::TreeItem(props) => (props.label.0.as_str().to_owned(), props.description.as_ref().map(|text| text.as_str().to_owned()), props.granularity.as_ref().map(|text| text.as_str().to_owned())),
        _ => panic!("expected a tree item"),
    };
    let mut row = child(child(branch, "solids"), "entity-12");
    let mut labels = Vec::new();
    for depth in 0..6 {
        labels.push(props(row).0);
        if depth == 3 {
            let reversed = child(row, "use-1");
            assert_eq!(props(child(row, "use-0")).1, Some(text(&fixture["expect"]["uses"][0])));
            assert_eq!(props(reversed).1, Some(text(&fixture["expect"]["uses"][1])));
            assert_ne!(child(row, "use-0").key, reversed.key);
        }
        if depth < 4 { row = child(row, "use-0"); }
        if depth == 4 { row = child(row, &format!("brep:{base}:solids-0-0-0-0-0-0")); }
    }
    assert_eq!(labels, serde_json::from_value::<Vec<String>>(fixture["expect"]["nested"].clone()).unwrap());
    assert_ne!(child(child(branch, "vertices"), &format!("{base}.vertex.2~{}~1~{}", text(&fixture["expect"]["handleHash"]), text(&fixture["expect"]["revisionHash"]))).key, row.key);
    let coedge = child(child(branch, "coedges"), "entity-9");
    assert_eq!(window_of(coedge).total, 4);
    let next = child(coedge, &format!("brep:{base}:coedges-0-2"));
    let previous = child(coedge, &format!("brep:{base}:coedges-0-3"));
    assert_eq!(props(next).0, props(previous).0);
    assert_ne!(next.key, previous.key);
    assert!(next.children.is_empty() && previous.children.is_empty());
    let edges = child(branch, "edges");
    assert_eq!(window_of(edges).total, 3);
    assert_eq!(edges.children.len(), 1);
    assert_eq!(props(&edges.children[0]).0, "Edge 5");
    for (group, kind, id) in [("faces", "face", "10"), ("edges", "edge", "5"), ("vertices", "vertex", "1")] {
        let index = fixture["expect"]["picks"][kind][id].as_u64().unwrap();
        let handle_hash = fixture["expect"]["handleHash"].as_str().unwrap();
        let revision_hash = fixture["expect"]["revisionHash"].as_str().unwrap();
        let target = format!("{base}.{kind}.{index}~{handle_hash}~{id}~{revision_hash}");
        assert_eq!(props(child(child(branch, group), &target)).2.as_deref(), Some(kind));
    }
    let mut locked = object.clone();
    locked.locked = true;
    let tree = build(&view, &locked);
    assert_eq!(props(child(child(child(&tree, "brep"), "edges"), "entity-5")).2, None);
    view.locale = Locale::De;
    let tree = build(&view, &object);
    let german = child(&tree, "brep").children.iter().map(|row| props(row).0).collect::<Vec<_>>();
    assert_eq!(german, serde_json::from_value::<Vec<String>>(fixture["expect"]["germanGroups"].clone()).unwrap());
}

#[semio_framework_async_macros::async_test]
async fn document_tree_selected_and_highlighted_ids_are_none_without_a_reference_selection() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let scene = default_document();
    let runtime = CadPlayRuntime::default();
    assert_eq!(document_tree_selected_ids(&scene, &runtime).expect("selection assembly"), None);
    assert_eq!(document_tree_highlighted_ids(&scene, &runtime).expect("highlight assembly"), None);
}

#[semio_framework_async_macros::async_test]
async fn document_tree_selected_ids_resolves_reference_selection() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let scene = forest_play_scene();
    let runtime = CadPlayRuntime { selected_reference_model_definition_id: Some(CAD_MODEL_DEFINITION_SHAPE.into()), selected_reference_id: Some("ref-concrete-forest".into()), ..CadPlayRuntime::default() };
    let selected = document_tree_selected_ids(&scene, &runtime).expect("selection assembly").expect("selected");
    assert!(selected.iter().any(|id| id == "cad-reference:spatial.shape:ref-concrete-forest"));
}

#[semio_framework_async_macros::async_test]
async fn cad_labels_translate_document_tree_panes_in_german() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let app = CadPlayApp::default();
    let scene = default_document();
    let history = empty_history();
    let doc = ArtifactView::new(&scene, &history);
    let config = CadConfig::default();
    let node = render_direct(&app, CAD_PLAY_BODY_ARTIFACT, &doc, &config, &wide_view_state(Locale::De)).expect("CAD UI assembly");
    let json = snapshot_json(node);
    assert!(json.contains("\"Form\""));
    assert!(json.contains("Gebäude"));
    assert!(json.contains("Energie"));
    assert!(json.contains("Tragwerk Klassisch"));
    assert!(json.contains("Referenzen"));
    assert!(json.contains("\"Knoten\""));
    assert!(!json.contains("\"Shape\""));
    assert!(!json.contains("Struktur Klassisch"));
}

const NODE_NAMES_FIXTURE: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/🕸️node-names/🔣️.json");

/// 🕸️ LAW: every fixture node reads in the viewer's language through `node_name` and through its tree row, and no node stores a language: a node added by the command carries an empty label.
#[semio_framework_async_macros::async_test]
async fn node_names_read_in_the_viewer_language_from_the_shared_fixture() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture = semio_framework_pack_json::parse(NODE_NAMES_FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("node names fixture");
    let cases = fixture.get("cases").and_then(semio_framework_pack_json::Value::as_array).expect("cases");
    assert!(cases.len() >= 5);
    for case in cases {
        let text = |key: &str| case.get(key).and_then(semio_framework_pack_json::Value::as_str).expect(key).to_string();
        let node = semio_s_artifact_cad_cad_model::snapshot::CadNode { id: text("id"), label: text("label"), kind: "group".into() };
        for (locale, key) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
            let labels = cad_labels(&ViewModel { locale, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) });
            assert_eq!(node_name(&node, labels), text(key), "{}", text("name"));
            let row = node_tree_item(&node, 0, labels).expect("the node row is admitted");
            let semio_plugin::Component::TreeItem(props) = &row.component else { panic!("a node row is a tree item") };
            assert_eq!(props.label.0.as_str(), text(key), "{}", text("name"));
            semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(row)).expect("the node row retires");
        }
    }
}

/// 🏷️ LAW: the Artifact panel tab reads "Artifact" and "Dokument", the framework's own wording for that well-known tab (framework resolver, shell chrome bundle and the translation-totality fixture), so the shell and the cad source never disagree.
#[test]
fn the_artifact_panel_tab_uses_the_framework_wording_in_english_and_german() {
    let label = definition().label;
    assert_eq!(label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En), FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL);
    assert_eq!(label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De), "Dokument");
}
