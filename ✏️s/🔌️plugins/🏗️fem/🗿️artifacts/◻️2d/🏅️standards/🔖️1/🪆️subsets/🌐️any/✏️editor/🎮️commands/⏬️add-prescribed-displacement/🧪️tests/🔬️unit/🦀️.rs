use crate::context::{dispatch, dispatch_refused, fem2d_app, history_verb};
use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dCommand;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemLoad;
 use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::add_prescribed_displacement::AddPrescribedDisplacement;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof;

fn settlement(node: &str, dof: FemDof) -> AddPrescribedDisplacement {
    AddPrescribedDisplacement { node_id: node.into(), dof, value: -0.005, case_id: Some("live".into()) }
}

#[semio_framework_async_macros::async_test]
async fn add_prescribed_displacement_moves_a_restrained_dof_and_undo_removes_it_2d() {
    let mut app = fem2d_app();
    let live = |app: &crate::context::Fem2dApp| app.snapshot_ref().load_cases.iter().find(|case| case.id == "live").expect("live").loads.clone();
    let before = live(&app).len();
    dispatch(&mut app, Fem2dCommand::AddPrescribedDisplacement(settlement("rc0", FemDof::Ty))).await;
    assert!(matches!(live(&app).last().expect("added"), FemLoad::Prescribed { node_id, dof, value, .. } if node_id == "rc0" && *dof == FemDof::Ty && *value == -0.005));
    history_verb(&mut app, "undo").await;
    assert_eq!(live(&app).len(), before);
}

#[semio_framework_async_macros::async_test]
async fn add_prescribed_displacement_refuses_an_unrestrained_dof_an_unknown_node_and_a_bad_value_2d() {
    let mut app = fem2d_app();
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddPrescribedDisplacement(settlement("rc0", FemDof::Rz))).await, "fem2d.prescribed.unrestrained");
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddPrescribedDisplacement(settlement("p8_l1", FemDof::Ty))).await, "fem2d.prescribed.unrestrained");
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddPrescribedDisplacement(settlement("nowhere", FemDof::Ty))).await, "fem2d.reference.node-unknown");
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddPrescribedDisplacement(AddPrescribedDisplacement { value: f64::NAN, ..settlement("rc0", FemDof::Ty) })).await, "fem2d.load.invalid");
}
