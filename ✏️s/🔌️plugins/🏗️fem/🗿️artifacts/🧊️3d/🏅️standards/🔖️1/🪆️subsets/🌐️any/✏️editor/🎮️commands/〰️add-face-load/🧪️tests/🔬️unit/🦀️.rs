use crate::context::{dispatch, dispatch_refused, fem3d_demo_app, history_verb};
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_face_load::{face_count, AddFaceLoad};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad;

fn face(solid: &str, face: u32) -> AddFaceLoad {
    AddFaceLoad { solid_id: solid.into(), face, fx: 100.0, fy: 0.0, fz: -2500.0, case_id: Some("live".into()) }
}

#[semio_framework_async_macros::async_test]
async fn add_face_load_adds_a_traction_to_the_case_and_undo_removes_it_3d() {
    let mut app = fem3d_demo_app().await;
    let live = |app: &crate::context::Fem3dApp| app.snapshot().expect("snapshot").load_cases.iter().find(|case| case.id == "live").expect("live").loads.clone();
    let before = live(&app).len();
    dispatch(&mut app, Fem3dCommand::AddFaceLoad(face("sol1", 1))).await;
    dispatch(&mut app, Fem3dCommand::AddFaceLoad(face("sol1", 3))).await;
    let loads = live(&app);
    assert!(matches!(&loads[before], FemLoad::Face { solid_id, face, fz, .. } if solid_id == "sol1" && *face == 1 && *fz == -2500.0));
    assert!(matches!(&loads[before + 1], FemLoad::Face { face, .. } if *face == 3));
    history_verb(&mut app, "undo").await;
    history_verb(&mut app, "undo").await;
    assert_eq!(live(&app).len(), before);
}

#[semio_framework_async_macros::async_test]
async fn add_face_load_refuses_an_unknown_solid_a_face_the_solid_lacks_and_a_non_finite_traction_3d() {
    let mut app = fem3d_demo_app().await;
    let count = face_count(&app.snapshot().expect("snapshot").solids[0]) as u32;
    assert_eq!(count, 6);
    assert_eq!(dispatch_refused(&mut app, Fem3dCommand::AddFaceLoad(face("nowhere", 0))).await.contains("fem3d.reference.solid-unknown"), true);
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddFaceLoad(face("sol1", count))).await.contains("fem3d.face-load.face-unknown"));
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddFaceLoad(AddFaceLoad { fz: f64::NAN, ..face("sol1", 1) })).await.contains("fem3d.load.invalid"));
}
