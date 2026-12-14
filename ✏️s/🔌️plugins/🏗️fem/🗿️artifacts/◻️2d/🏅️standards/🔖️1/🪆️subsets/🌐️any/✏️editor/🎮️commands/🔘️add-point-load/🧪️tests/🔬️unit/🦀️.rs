use crate::context::{dispatch, dispatch_refused, fem2d_app, history_verb};
use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dCommand;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemLoad;
 use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::add_point_load::{inside, AddPointLoad};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemRegion;

fn point(x: f64, y: f64) -> AddPointLoad {
    AddPointLoad { region_id: "r1".into(), x, y, fx: 3.0, fy: -4.0, case_id: Some("live".into()) }
}

#[semio_framework_async_macros::async_test]
async fn add_point_load_adds_a_force_inside_the_region_and_undo_removes_it_2d() {
    let mut app = fem2d_app();
    let count = |app: &crate::context::Fem2dApp| app.snapshot_ref().load_cases.iter().find(|case| case.id == "live").expect("live").loads.len();
    let before = count(&app);
    dispatch(&mut app, Fem2dCommand::AddPointLoad(point(11.0, 2.8))).await;
    assert_eq!(count(&app), before + 1);
    let live = app.snapshot_ref().load_cases.iter().find(|case| case.id == "live").expect("live").loads.last().expect("added").clone();
    assert!(matches!(live, FemLoad::Point { x, y, fx, fy, .. } if (x, y, fx, fy) == (11.0, 2.8, 3.0, -4.0)));
    history_verb(&mut app, "undo").await;
    assert_eq!(count(&app), before);
}

#[semio_framework_async_macros::async_test]
async fn add_point_load_refuses_points_outside_the_region_unknown_regions_and_bad_numbers_2d() {
    let mut app = fem2d_app();
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddPointLoad(point(5.0, 5.0))).await, "fem2d.point-load.outside");
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddPointLoad(AddPointLoad { region_id: "nowhere".into(), ..point(11.0, 2.8) })).await, "fem2d.reference.region-unknown");
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddPointLoad(AddPointLoad { fx: f64::INFINITY, ..point(11.0, 2.8) })).await, "fem2d.load.invalid");
}

#[test]
fn a_point_is_inside_when_it_is_in_the_outline_outside_every_hole_or_on_a_boundary() {
    let region = FemRegion { id: "r".into(), name: "r".into(), outline: vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]], holes: vec![vec![[1.0, 1.0], [2.0, 1.0], [2.0, 2.0], [1.0, 2.0]]], thickness: 0.1, material_id: "m".into(), mesh_size: 1.0 };
    assert!(inside(&region, 3.0, 3.0) && inside(&region, 0.0, 2.0) && inside(&region, 1.0, 1.5));
    assert!(!inside(&region, 1.5, 1.5) && !inside(&region, 5.0, 1.0) && !inside(&region, -0.1, 2.0));
}
