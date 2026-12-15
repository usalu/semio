use crate::context::{dispatch, dispatch_refused, fem3d_demo_app, history_verb};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof;
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_prescribed_displacement::AddPrescribedDisplacement;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad;

fn settlement(node: &str, dof: FemDof, value: f64) -> AddPrescribedDisplacement {
    AddPrescribedDisplacement { node_id: node.into(), dof, value, case_id: Some("live".into()) }
}

#[semio_framework_async_macros::async_test]
async fn add_prescribed_displacement_adds_a_settlement_and_undo_removes_it_3d() {
    let mut app = fem3d_demo_app().await;
    let live = |app: &crate::context::Fem3dApp| app.snapshot().expect("snapshot").load_cases.iter().find(|case| case.id == "live").expect("live").loads.clone();
    let before = live(&app).len();
    dispatch(&mut app, Fem3dCommand::AddPrescribedDisplacement(settlement("n00_g", FemDof::Tz, -0.01))).await;
    assert!(matches!(&live(&app)[before], FemLoad::Prescribed { node_id, dof, value, .. } if node_id == "n00_g" && *dof == FemDof::Tz && *value == -0.01));
    history_verb(&mut app, "undo").await;
    assert_eq!(live(&app).len(), before);
}

#[semio_framework_async_macros::async_test]
async fn add_prescribed_displacement_refuses_an_unrestrained_dof_an_unknown_node_and_a_non_finite_value_3d() {
    let mut app = fem3d_demo_app().await;
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddPrescribedDisplacement(settlement("n20_l1", FemDof::Tz, -0.01))).await.contains("fem3d.prescribed.unrestrained"));
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddPrescribedDisplacement(settlement("nowhere", FemDof::Tz, -0.01))).await.contains("fem3d.reference.node-unknown"));
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddPrescribedDisplacement(settlement("n00_g", FemDof::Tz, f64::NAN))).await.contains("fem3d.load.invalid"));
}
