use semio_framework_3d::mesh::{MeshModelingOps};
extern crate semio_os_kernel as protocol;
#[path = "../../../../🧪️tests/🧰️support/🦀️.rs"]
mod context;
use semio_s_artifact_lowpoly_lowpoly_panels::document::*;
use semio_s_artifact_lowpoly_lowpoly_engine::LowpolyDocument;
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::LowpolyLabels;
use semio_s_artifact_lowpoly_lowpoly_view::{document_object_row_id, document_target_row_id, resolve_active_object_id, LowpolyView, MESH_GRANULARITY_OBJECT, MESH_INTERACTION_DOMAIN};
use semio_plugin::PanelTabDefinition;
use semio_plugin::TreeWindows;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::lowpoly_play_labels;
use crate::context::render as render_body;
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LowpolyGroup, snapshot::LowpolyObject, snapshot::LowpolySelection, snapshot::LowpolySnapshot, snapshot::LowpolyTransform};
use semio_framework_3d::mesh::HalfedgeMesh;
use semio_plugin::{TreeWindowRequest, ViewModel, TREE_WINDOW_DEFAULT_ROWS, TREE_WINDOW_PATH_SEPARATOR};

#[semio_framework_async_macros::async_test]
async fn definition_binds_the_framework_document_tab_to_this_body_key() {
    let definition: PanelTabDefinition = definition();
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_ARTIFACT_ID);
    assert_eq!(definition.body_key.as_deref(), Some(LOWPOLY_PLAY_BODY_ARTIFACT));
}

#[semio_framework_async_macros::async_test]
async fn document_tree_lists_active_object() {
    let mut a = crate::context::app().await;
    assert!(render_body(&mut a, LOWPOLY_PLAY_BODY_ARTIFACT).await.contains("lowpoly-document."));
}

//#region 🪟️WindowLaws
fn object(index: usize, mesh_state: Option<&semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState>) -> LowpolyObject {
    let id = format!("obj-{index}");
    let mesh = mesh_state.map(|state| semio_s_artifact_lowpoly_lowpoly_model::snapshot::managed_mesh_child_handle(&id, state));
    LowpolyObject { texture_size: None, id, name: format!("Object {index}"), transform: LowpolyTransform::default(), smooth_shading: false, mesh, paint_layers: Vec::new(), mesh_content: String::new(), mesh_state: mesh_state.cloned() }
}

/// 🪟️ A document of `objects` objects whose ACTIVE first one carries a several-hundred-element mesh (an
/// ico sphere at three subdivisions: 642 vertices, 1920 edges, 1280 faces) — the shape that used to fail
/// the whole panel with `ui.fixed-capacity` at the thirty-third vertex row.
///
/// 🧾️ Only `obj-0` is loaded into the compute session: `LowpolyDocument` materialises a 4 MiB paint
/// buffer per object it holds, and the panel reads a missing object's counts as zero anyway — which is
/// exactly the "many cheap siblings, one dense subject" shape these laws need.
fn oversized(objects: usize) -> (LowpolySnapshot, LowpolyConfig, LowpolyDocument) {
    let dense = semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState::from_mesh(HalfedgeMesh::ico_sphere_prim(1.0, 3).expect("ico sphere"));
    let loaded = LowpolySnapshot { objects: vec![object(0, Some(&dense))], ..Default::default() };
    let mut snapshot = LowpolySnapshot { objects: (0..objects).map(|index| object(index, None)).collect(), ..Default::default() };
    if let Some(object) = snapshot.objects.first_mut() { object.mesh = loaded.objects[0].mesh.clone(); }
    let config = LowpolyConfig { active_object_id: "obj-0".into(), ..Default::default() };
    let doc = LowpolyDocument::with_context(loaded, "obj-0".into(), LowpolySelection::default()).expect("compute session");
    (snapshot, config, doc)
}

/// 🪟️ The panel body exactly as the host reads it, for the host-known windows in `requests`.
fn window_body(snapshot: &LowpolySnapshot, config: &LowpolyConfig, doc: &LowpolyDocument, requests: Vec<TreeWindowRequest>) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view_state = ViewModel { tree_windows: requests, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let labels = lowpoly_play_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let node = render(LowpolyView { snapshot, config }, doc, labels, &TreeWindows::for_body(&view_state, LOWPOLY_PLAY_BODY_ARTIFACT)).expect("lowpoly document tree assembly");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("lowpoly document tree projection")
}

fn request(node_key: &str, open: Option<bool>, offset: u32, rows: u32) -> TreeWindowRequest {
    TreeWindowRequest { body_key: LOWPOLY_PLAY_BODY_ARTIFACT.into(), node_key: node_key.into(), open, offset, rows }
}

/// 🔑️ A nested container is addressed by its window PATH — the enclosing windowed containers' keys,
/// outermost first, joined by `TREE_WINDOW_PATH_SEPARATOR` — never by its bare node key (`TreeWindows::path_of`).
fn window_path(keys: &[&str]) -> String {
    keys.join(TREE_WINDOW_PATH_SEPARATOR)
}

fn object_path(index: usize) -> String {
    window_path(&["lowpoly-play-document.meshes", &format!("lowpoly-document.obj-{index}")])
}

fn group_path(index: usize, mode: &str) -> String {
    window_path(&["lowpoly-play-document.meshes", &format!("lowpoly-document.obj-{index}"), &format!("lowpoly-document.obj-{index}.{mode}.group")])
}

fn vertex_group_key() -> String {
    group_path(0, "vertex")
}

/// 🪟️ Law (a): every container at ALL THREE levels stamps its full extent — the meshes section over the
/// objects, the active object row over its three groups, and the vertex group over its 642 raw ids —
/// while the first paint materialises about one viewport of rows and invents no `+N`.
#[test]
fn an_oversized_document_stamps_every_level_and_never_a_continuation_row() {
    let (snapshot, config, doc) = oversized(250);
    let vertices = doc.mesh_at(0).expect("the dense mesh").vertex_count();
    assert!(vertices >= 300, "the law (a) fixture must exercise the third level: {vertices} vertices");
    let json = window_body(
        &snapshot,
        &config,
        &doc,
        vec![request("lowpoly-play-document.meshes", Some(true), 0, 2), request(&object_path(0), Some(true), 0, 3), request(&vertex_group_key(), Some(true), 0, 12)],
    );
    assert!(json.contains("\"total\":250"), "the meshes section stamps the whole document: {json}");
    assert!(json.contains("\"total\":3"), "the open object row stamps its three component groups: {json}");
    assert!(json.contains(&format!("\"total\":{vertices}")), "the vertex group stamps every raw element id: {json}");
    assert!(!json.contains(".more"), "no continuation row survives: {json}");
    assert!(!json.contains("\"+"), "no `+N` label survives: {json}");
    assert!(json.matches("\"key\":\"lowpoly-document.").count() <= TREE_WINDOW_DEFAULT_ROWS as usize, "a window materialises about one viewport: {json}");
    let cold = window_body(&snapshot, &config, &doc, Vec::new());
    assert!(cold.contains("\"total\":250"), "the first paint stamps the whole document too: {cold}");
    assert!(cold.matches("\"key\":\"lowpoly-document.").count() <= TREE_WINDOW_DEFAULT_ROWS as usize, "the first paint materialises about one viewport: {cold}");
}

/// 📁️ A document with groups shows every group with its members, however deep; a click on a group row selects the group.
#[test]
fn groups_and_their_members_are_rows_of_the_tree() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📁️grouped-tree/🔣️.json")).expect("grouped tree");
    let (mut snapshot, config, doc) = oversized(case["objects"].as_u64().expect("objects") as usize);
    let names = |value: &serde_json::Value| value.as_array().expect("ids").iter().map(|id| id.as_str().expect("id").to_string()).collect::<Vec<_>>();
    snapshot.groups = case["groups"].as_array().expect("groups").iter().map(|group| LowpolyGroup { id: group["id"].as_str().expect("id").into(), name: group["name"].as_str().expect("name").into(), members: names(&group["members"]) }).collect();
    let json = window_body(&snapshot, &config, &doc, Vec::new());
    let shown: Vec<usize> = names(&case["rows"]).iter().map(|id| json.find(&format!("\"key\":\"lowpoly-document.{id}\"")).unwrap_or_else(|| panic!("{id} is a row: {json}"))).collect();
    assert!(shown.is_sorted(), "the rows stand in outline order: {json}");
    assert_eq!(json.matches("\"activation\":\"selectGroup\"").count(), case["groups"].as_array().expect("groups").len(), "{json}");
}

/// 🪟️ Law (b): a container the host closed stamps its total and materialises nothing — the component
/// groups are authored closed, so an unopened one costs nothing but its own row.
#[test]
fn a_closed_container_stamps_its_total_and_materialises_no_children() {
    let (snapshot, config, doc) = oversized(4);
    let vertices = doc.mesh_at(0).expect("the dense mesh").vertex_count();
    let json = window_body(&snapshot, &config, &doc, vec![request(&object_path(0), Some(true), 0, 3), request(&vertex_group_key(), Some(false), 0, 0)]);
    assert!(json.contains(&format!("\"total\":{vertices}")), "a closed group still stamps its extent: {json}");
    assert!(!json.contains("\"key\":\"lowpoly-document.obj-0.vertex.0\""), "a closed group materialises no element row: {json}");
    let closed_section = window_body(&snapshot, &config, &doc, vec![request("lowpoly-play-document.meshes", Some(false), 0, 0)]);
    assert!(closed_section.contains("\"total\":4"), "a closed section still stamps its extent: {closed_section}");
    assert!(!closed_section.contains("\"key\":\"lowpoly-document.obj-0\""), "a closed section materialises no object row: {closed_section}");
}

/// 🪟️ Law (c): a host window materialises exactly `[offset, offset + rows)`, keyed by the RAW mesh
/// target id the interaction domain itself addresses.
#[test]
fn a_host_window_materialises_exactly_its_slice() {
    let (snapshot, config, doc) = oversized(4);
    let json = window_body(&snapshot, &config, &doc, vec![request(&object_path(0), Some(true), 0, 3), request(&vertex_group_key(), Some(true), 100, 10)]);
    assert!(json.contains("\"offset\":100"), "the group reports its offset: {json}");
    for id in 100..110 {
        assert!(json.contains(&format!("\"key\":\"lowpoly-document.obj-0.vertex.{id}\"")), "vertex {id} is inside the window: {json}");
    }
    assert!(!json.contains("\"key\":\"lowpoly-document.obj-0.vertex.99\""), "the row before the window stays out: {json}");
    assert!(!json.contains("\"key\":\"lowpoly-document.obj-0.vertex.110\""), "the row after the window stays out: {json}");
}

/// 🪟️ Law (d): the tree binds the "mesh" domain ONCE and every pick row carries only its granularity —
/// the per-row `interactionSelect` argument map is gone. A face row keeps its own `flipFaces` ROW
/// action, which is not a pick and therefore untouched by the domain migration.
#[test]
fn pick_rows_carry_granularity_while_the_tree_carries_the_one_interaction_select() {
    let (snapshot, config, doc) = oversized(2);
    let json = window_body(&snapshot, &config, &doc, vec![request(&object_path(0), Some(true), 0, 3), request(&group_path(0, "face"), Some(true), 0, 6)]);
    assert!(json.contains("\"interactionDomain\":\"mesh\""), "the tree binds the mesh domain: {json}");
    assert_eq!(json.matches("interactionSelect").count(), 1, "exactly one tree-level interactionSelect binding: {json}");
    assert!(json.contains("\"granularity\":\"object\""), "object rows are pick targets: {json}");
    assert!(json.contains("\"granularity\":\"face\""), "face rows are pick targets: {json}");
    assert!(json.contains("flipFaces"), "a face row keeps its own flip-normal row action: {json}");
    let revision = &snapshot.objects[0].mesh.as_ref().unwrap().child_id;
    assert!(json.contains("\"meshRevision\"") && json.contains(revision), "a face action keeps its source mesh revision: {json}");
}
/// 📁️ Groups nest in the tree; group and object rows rename in place, drag, drop and carry visibility and lock icons.
#[test]
fn groups_nest_and_every_outline_row_renames_drags_and_flags() {
    let (mut snapshot, _, doc) = oversized(3);
    snapshot.groups = vec![
        LowpolyGroup { id: "grp-outer".into(), name: "Outer".into(), members: vec!["grp-inner".into(), "obj-1".into()] },
        LowpolyGroup { id: "grp-inner".into(), name: "Inner".into(), members: vec!["obj-2".into()] },
    ];
    let config = LowpolyConfig { active_object_id: "obj-0".into(), utility_params_json: "{\"hiddenObjects\":[\"obj-2\"],\"lockedObjects\":[\"obj-1\"]}".into(), ..Default::default() };
    let outer = window_path(&["lowpoly-play-document.meshes", "lowpoly-document.grp-outer"]);
    let inner = window_path(&["lowpoly-play-document.meshes", "lowpoly-document.grp-outer", "lowpoly-document.grp-inner"]);
    let json = window_body(&snapshot, &config, &doc, vec![request(&outer, Some(true), 0, 8), request(&inner, Some(true), 0, 8)]);
    for needle in ["lowpoly-document.grp-outer", "lowpoly-document.grp-inner", "Outer", "Inner", "renameGroup", "patchObject", "selectGroup", "moveObjectOrder", "eye-off", "\"lock\"", semio_ui_contract::TREE_ROW_REORDER_MIME, semio_ui_contract::TREE_ROW_NEST_MIME] {
        assert!(json.contains(needle), "{needle} is missing: {json}");
    }
}
//#endregion 🪟️WindowLaws
