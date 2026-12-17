use fem_mesh_inspector_2d_panels::{artifact, inspection};
use semio_plugin::{BuiltNode, TreeWindowRequest, TreeWindows, ViewModel};
use semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::{fem2d_entity_kind, fem2d_entity_model_point, fem2d_entity_target_id, fem2d_interaction_topology, Fem2dInteractionSnapshot, FEM2D_GRANULARITY_MESH_SIZE, FEM2D_INTERACTION_DOMAIN};
use semio_s_artifact_fem_2d_editor_terminology::editor::fem2d::terminology::fem2d_labels;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::{io::text::snapshot::default_fem2d_snapshot, schema::snapshot::Fem2dSnapshotRetiring, schema::structure::{FemMeshSize, FemMeshTarget}};
use semio_ui_contract::{Component, UiValue};
use semio_ui_locale::{Locale, Terminology};

fn find<'a>(node: &'a BuiltNode, key: &str) -> Option<&'a BuiltNode> {
    if node.key.as_str() == key { return Some(node); }
    node.children.iter().find_map(|child| find(child, key))
}

fn tree_action(node: &BuiltNode) -> Option<(String, Vec<(String, String)>)> {
    let Component::TreeItem(props) = &node.component else { return None };
    let target = props.target.as_ref()?;
    let verb = target.activation.as_ref()?.as_str().to_owned();
    let text_args = target.args.as_ref()?.iter().filter_map(|(key, value)| {
        let UiValue::Text(value) = value else { return None };
        Some((key.as_str().to_owned(), value.as_str().to_owned()))
    }).collect();
    Some((verb, text_args))
}

#[test]
fn actual_2d_outliner_and_inspector_use_the_same_override() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../✏️s/🔌️plugins/🏗️fem/🧪️tests/🎚️config/mesh-override-window.json")).unwrap();
    let id = fixture["window"]["lastId"].as_str().unwrap();
    let at = [fixture["point"][0].as_f64().unwrap(), fixture["point"][1].as_f64().unwrap()];
    let mut snapshot = default_fem2d_snapshot().unwrap();
    snapshot.mesh.get_or_insert_with(Default::default).sizes.push(FemMeshSize {
        id: id.into(), target: Box::new(FemMeshTarget::Point { at }), size: 0.2, radius: Some(0.7),
    });
    let doc = Fem2dSnapshotRetiring::new(snapshot);
    let node_id = doc.nodes[0].id.as_str();
    let node = fem2d_entity_target_id("node", node_id).unwrap();
    let target = fem2d_entity_target_id(FEM2D_GRANULARITY_MESH_SIZE, id).unwrap();
    let selected = Fem2dInteractionSnapshot { selected_ids: vec![target.clone()], ..Default::default() };
    let view = ViewModel {
        tree_windows: vec![TreeWindowRequest { body_key: artifact::BODY_KEY.into(), node_key: "fem2d-play-artifact.mesh-sizes".into(), open: Some(true), offset: 0, rows: 8 }],
        ..ViewModel::new(Locale::En, Terminology::Native)
    };
    let labels = fem2d_labels(&view);
    let outliner = artifact::render(&doc, &selected, labels, &TreeWindows::for_body(&view, artifact::BODY_KEY)).expect("outliner");
    let found = find(&outliner, &target).is_some();
    semio_plugin::retire_unplaced(outliner);
    assert!(found, "the outliner has the canonical mesh override row");
    assert_eq!(fem2d_entity_kind(&doc, &target), Some(FEM2D_GRANULARITY_MESH_SIZE));
    assert_eq!(fem2d_entity_model_point(&doc, &target), Some((at[0], at[1])));
    let topology = fem2d_interaction_topology(&doc);
    assert!(topology.domains[FEM2D_INTERACTION_DOMAIN].ordered.iter().any(|entry| entry.id == target));
    let selected_node = Fem2dInteractionSnapshot { selected_ids: vec![node], ..Default::default() };
    let inspector = inspection::render(&doc, &selected_node, labels, &TreeWindows::unhosted()).expect("node Inspector");
    let action = find(&inspector, "fem2d-play-inspection.add.node").and_then(tree_action);
    semio_plugin::retire_unplaced(inspector);
    let (verb, args) = action.expect("contextual create action");
    assert_eq!(verb, "addMeshSize");
    assert!(args.contains(&("targetId".into(), node_id.into())));
    let inspector = inspection::render(&doc, &selected, labels, &TreeWindows::unhosted()).expect("mesh override Inspector");
    let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(inspector)).unwrap();
    assert!(projection.contains("fem2d-play-inspection.mesh-size.id"));
    assert!(projection.contains(&format!("fem2d-play-inspection.size.{id}.x.control")));
    assert!(projection.contains(&format!("fem2d-play-inspection.size.{id}.remove")));
    assert!(projection.contains("focusEntity"));
}
