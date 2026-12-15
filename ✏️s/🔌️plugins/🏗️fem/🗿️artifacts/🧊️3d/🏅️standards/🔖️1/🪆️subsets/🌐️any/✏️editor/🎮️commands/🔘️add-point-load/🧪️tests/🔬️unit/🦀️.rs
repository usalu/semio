use crate::context::{dispatch, dispatch_refused, fem3d_demo_app, history_verb};
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_point_load::{inside, AddPointLoad};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemAxis, FemLoad, FemSolid};

fn point(solid: &str, x: f64, y: f64, z: f64) -> AddPointLoad {
    AddPointLoad { solid_id: solid.into(), x, y, z, fx: 0.0, fy: 0.0, fz: -1000.0, case_id: Some("live".into()) }
}

#[test]
fn inside_checks_extrusion_range_outline_and_holes_3d() {
    let solid = FemSolid { id: "s".into(), name: "s".into(), outline: vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]], holes: vec![vec![[1.0, 1.0], [2.0, 1.0], [2.0, 2.0], [1.0, 2.0]]], base_z: 1.0, height: 0.5, layers: 1, mesh_size: None, material_id: "m".into(), axis: FemAxis::Z };
    assert!(inside(&solid, [3.0, 3.0, 1.25]));
    assert!(inside(&solid, [0.0, 2.0, 1.0]));
    assert!(inside(&solid, [1.0, 1.5, 1.5]));
    assert!(!inside(&solid, [1.5, 1.5, 1.25]));
    assert!(!inside(&solid, [5.0, 1.0, 1.25]));
    assert!(!inside(&solid, [3.0, 3.0, 0.9]));
    assert!(!inside(&solid, [3.0, 3.0, 1.6]));
}

#[semio_framework_async_macros::async_test]
async fn add_point_load_adds_a_force_inside_the_solid_and_undo_removes_it_3d() {
    let mut app = fem3d_demo_app().await;
    let live = |app: &crate::context::Fem3dApp| app.snapshot().expect("snapshot").load_cases.iter().find(|case| case.id == "live").expect("live").loads.clone();
    let before = live(&app).len();
    dispatch(&mut app, Fem3dCommand::AddPointLoad(point("sol1", 11.0, 1.0, 0.25))).await;
    assert!(matches!(&live(&app)[before], FemLoad::Point { solid_id, x, z, fz, .. } if solid_id == "sol1" && *x == 11.0 && *z == 0.25 && *fz == -1000.0));
    history_verb(&mut app, "undo").await;
    assert_eq!(live(&app).len(), before);
}

#[semio_framework_async_macros::async_test]
async fn add_point_load_refuses_a_point_outside_an_unknown_solid_and_a_non_finite_force_3d() {
    let mut app = fem3d_demo_app().await;
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddPointLoad(point("sol1", 99.0, 1.0, 0.25))).await.contains("fem3d.point-load.outside"));
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddPointLoad(point("sol1", 11.0, 1.0, 5.0))).await.contains("fem3d.point-load.outside"));
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddPointLoad(point("nowhere", 11.0, 1.0, 0.25))).await.contains("fem3d.reference.solid-unknown"));
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddPointLoad(AddPointLoad { fx: f64::INFINITY, ..point("sol1", 11.0, 1.0, 0.25) })).await.contains("fem3d.load.invalid"));
}
