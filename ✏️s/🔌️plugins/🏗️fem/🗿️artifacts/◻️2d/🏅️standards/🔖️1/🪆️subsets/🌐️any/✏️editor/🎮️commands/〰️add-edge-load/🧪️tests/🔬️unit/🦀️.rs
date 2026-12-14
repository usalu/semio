use crate::context::{dispatch, dispatch_refused, fem2d_app, history_verb};
use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dCommand;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemLoad;
 use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::add_edge_load::AddEdgeLoad;

fn edge(region: &str, edge: u32) -> AddEdgeLoad {
    AddEdgeLoad { region_id: region.into(), edge, fx0: 10.0, fy0: -20.0, case_id: Some("dead".into()), ..Default::default() }
}

fn dead_loads(app: &crate::context::Fem2dApp) -> Vec<FemLoad> {
    app.snapshot_ref().load_cases.iter().find(|case| case.id == "dead").expect("dead").loads.clone()
}

#[semio_framework_async_macros::async_test]
async fn add_edge_load_adds_a_uniform_traction_and_undo_removes_it_2d() {
    let mut app = fem2d_app();
    let before = dead_loads(&app).len();
    dispatch(&mut app, Fem2dCommand::AddEdgeLoad(edge("r1", 2))).await;
    let loads = dead_loads(&app);
    assert_eq!(loads.len(), before + 1);
    let FemLoad::Edge { region_id, edge, fx0, fy0, fx1, fy1, .. } = loads.last().expect("added") else { panic!("an edge load") };
    assert_eq!((region_id.as_str(), *edge, *fx0, *fy0, *fx1, *fy1), ("r1", 2, 10.0, -20.0, 10.0, -20.0), "an end traction left out repeats the start");
    history_verb(&mut app, "undo").await;
    assert_eq!(dead_loads(&app).len(), before);
}

#[semio_framework_async_macros::async_test]
async fn add_edge_load_keeps_a_linearly_varying_traction_2d() {
    let mut app = fem2d_app();
    dispatch(&mut app, Fem2dCommand::AddEdgeLoad(AddEdgeLoad { fx1: Some(0.0), fy1: Some(5.0), ..edge("r1", 0) })).await;
    let FemLoad::Edge { fx1, fy1, .. } = dead_loads(&app).last().expect("added").clone() else { panic!("an edge load") };
    assert_eq!((fx1, fy1), (0.0, 5.0));
}

#[semio_framework_async_macros::async_test]
async fn add_edge_load_refuses_an_unknown_region_an_unknown_edge_and_a_non_finite_traction_2d() {
    let mut app = fem2d_app();
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddEdgeLoad(edge("nowhere", 0))).await, "fem2d.reference.region-unknown");
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddEdgeLoad(edge("r1", 4))).await, "fem2d.edge-load.edge-unknown");
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddEdgeLoad(AddEdgeLoad { fx0: f64::NAN, ..edge("r1", 0) })).await, "fem2d.load.invalid");
}
