use crate::context::{dispatch, dispatch_refused, fem3d_demo_app, history_verb};
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_thermal_load::AddThermalLoad;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_material::PatchMaterial;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad;

fn thermal(solid: Option<&str>, element: Option<&str>) -> AddThermalLoad {
    AddThermalLoad { solid_id: solid.map(str::to_string), element_id: element.map(str::to_string), delta_t: 30.0, case_id: Some("live".into()) }
}

#[semio_framework_async_macros::async_test]
async fn add_thermal_load_adds_a_solid_and_a_member_temperature_change_and_undo_removes_them_3d() {
    let mut app = fem3d_demo_app().await;
    let live = |app: &crate::context::Fem3dApp| app.snapshot().expect("snapshot").load_cases.iter().find(|case| case.id == "live").expect("live").loads.clone();
    let before = live(&app).len();
    dispatch(&mut app, Fem3dCommand::AddThermalLoad(thermal(Some("sol1"), None))).await;
    dispatch(&mut app, Fem3dCommand::AddThermalLoad(thermal(None, Some("e1")))).await;
    let loads = live(&app);
    assert!(matches!(&loads[before], FemLoad::Thermal { solid_id, delta_t, .. } if solid_id == "sol1" && *delta_t == 30.0));
    assert!(matches!(&loads[before + 1], FemLoad::MemberThermal { element_id, delta_t, .. } if element_id == "e1" && *delta_t == 30.0));
    history_verb(&mut app, "undo").await;
    history_verb(&mut app, "undo").await;
    assert_eq!(live(&app).len(), before);
}

#[semio_framework_async_macros::async_test]
async fn add_thermal_load_refuses_a_material_without_alpha_a_bad_target_and_unknown_ids_3d() {
    let mut app = fem3d_demo_app().await;
    dispatch(&mut app, Fem3dCommand::PatchMaterial(PatchMaterial { id: "concrete".into(), field: "alpha".into(), value: "0".into() })).await;
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddThermalLoad(thermal(Some("sol1"), None))).await.contains("fem3d.thermal.alpha-zero"));
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddThermalLoad(thermal(None, None))).await.contains("fem3d.thermal.target"));
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddThermalLoad(thermal(Some("sol1"), Some("e1")))).await.contains("fem3d.thermal.target"));
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddThermalLoad(thermal(Some("nowhere"), None))).await.contains("fem3d.reference.solid-unknown"));
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddThermalLoad(thermal(None, Some("nowhere")))).await.contains("fem3d.reference.element-unknown"));
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddThermalLoad(AddThermalLoad { delta_t: -300.0, ..thermal(None, Some("e1")) })).await.contains("fem3d.load.invalid"));
}
