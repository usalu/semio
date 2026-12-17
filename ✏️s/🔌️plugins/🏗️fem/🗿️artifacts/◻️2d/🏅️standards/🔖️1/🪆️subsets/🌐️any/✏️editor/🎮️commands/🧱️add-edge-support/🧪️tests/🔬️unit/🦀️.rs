use crate::context::{dispatch, dispatch_refused, fem2d_app, history_verb};
use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dCommand;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::add_edge_support::AddEdgeSupport;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::patch_support::PatchSupport;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemDof, FemSupportEdge, FemSupportSpring};

fn on_region(region: &str, edge: u32, fixed: Vec<FemDof>) -> AddEdgeSupport {
    AddEdgeSupport { region_id: Some(region.into()), edge: Some(edge), fixed, ..Default::default() }
}

#[semio_framework_async_macros::async_test]
async fn add_edge_support_clamps_a_region_edge_and_undo_removes_it_2d() {
    let mut app = fem2d_app();
    let count = app.snapshot_ref().supports.len();
    dispatch(&mut app, Fem2dCommand::AddEdgeSupport(on_region("r1", 3, vec![FemDof::Tx, FemDof::Ty]))).await;
    let added = app.snapshot_ref().supports.last().expect("added").clone();
    assert_eq!((added.node_id.as_str(), added.fixed.clone(), added.edge.clone()), ("", vec![FemDof::Tx, FemDof::Ty], FemSupportEdge { region_id: "r1".into(), index: 3, end_node_id: String::new() }));
    history_verb(&mut app, "undo").await;
    assert_eq!(app.snapshot_ref().supports.len(), count);
}

#[semio_framework_async_macros::async_test]
async fn add_edge_support_on_a_segment_carries_a_distributed_spring_2d() {
    let mut app = fem2d_app();
    let nodes: Vec<String> = app.snapshot_ref().nodes.iter().take(2).map(|node| node.id.to_string()).collect();
    let payload = AddEdgeSupport { start_node_id: Some(nodes[0].clone()), end_node_id: Some(nodes[1].clone()), fixed: vec![FemDof::Ty], spring_tx: Some(2.0e6), ..Default::default() };
    dispatch(&mut app, Fem2dCommand::AddEdgeSupport(payload)).await;
    let added = app.snapshot_ref().supports.last().expect("added").clone();
    assert_eq!((added.node_id.clone(), added.edge.end_node_id.clone(), added.spring), (nodes[0].clone(), nodes[1].clone(), FemSupportSpring { tx: 2.0e6, ty: 0.0, rz: 0.0 }));
}

#[semio_framework_async_macros::async_test]
async fn add_edge_support_refuses_an_unknown_region_edge_node_a_rotation_and_a_spring_on_a_restrained_dof_2d() {
    let mut app = fem2d_app();
    assert!(dispatch_refused(&mut app, Fem2dCommand::AddEdgeSupport(on_region("nowhere", 0, vec![FemDof::Tx]))).await.contains("fem2d.reference.region-unknown"));
    assert!(dispatch_refused(&mut app, Fem2dCommand::AddEdgeSupport(on_region("r1", 9, vec![FemDof::Tx]))).await.contains("fem2d.edge-load.edge-unknown"));
    let ghost = AddEdgeSupport { start_node_id: Some("ghost".into()), end_node_id: Some("ghost2".into()), fixed: vec![FemDof::Tx], ..Default::default() };
    assert!(dispatch_refused(&mut app, Fem2dCommand::AddEdgeSupport(ghost)).await.contains("fem2d.reference.node-unknown"));
    assert!(dispatch_refused(&mut app, Fem2dCommand::AddEdgeSupport(on_region("r1", 0, vec![FemDof::Rz]))).await.contains("fem2d.support.invalid"));
    assert!(dispatch_refused(&mut app, Fem2dCommand::AddEdgeSupport(AddEdgeSupport { spring_tx: Some(1.0), ..on_region("r1", 0, vec![FemDof::Tx]) })).await.contains("fem2d.support.invalid"));
}

#[semio_framework_async_macros::async_test]
async fn patch_support_moves_a_line_support_to_another_edge_and_back_2d() {
    let mut app = fem2d_app();
    dispatch(&mut app, Fem2dCommand::AddEdgeSupport(on_region("r1", 3, vec![FemDof::Tx]))).await;
    let id = app.snapshot_ref().supports.last().expect("added").id.clone();
    dispatch(&mut app, Fem2dCommand::PatchSupport(PatchSupport { id: id.clone(), field: "edgeIndex".into(), value: "1".into() })).await;
    assert_eq!(app.snapshot_ref().supports.last().expect("patched").edge.index, 1);
    assert!(dispatch_refused(&mut app, Fem2dCommand::PatchSupport(PatchSupport { id: id.clone(), field: "edgeIndex".into(), value: "9".into() })).await.contains("fem2d.edge-load.edge-unknown"));
    history_verb(&mut app, "undo").await;
    assert_eq!(app.snapshot_ref().supports.last().expect("undone").edge.index, 3);
}
