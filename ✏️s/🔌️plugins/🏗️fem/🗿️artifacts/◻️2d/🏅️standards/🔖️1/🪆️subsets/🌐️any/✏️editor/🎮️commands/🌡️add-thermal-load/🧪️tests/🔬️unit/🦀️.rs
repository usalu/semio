use crate::context::{dispatch, dispatch_refused, fem2d_app, history_verb};
use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dCommand;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemLoad;
 use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::add_thermal_load::AddThermalLoad;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::patch_material::PatchMaterial;

fn thermal(region: Option<&str>, element: Option<&str>) -> AddThermalLoad {
    AddThermalLoad { region_id: region.map(str::to_string), element_id: element.map(str::to_string), delta_t: 30.0, case_id: Some("live".into()) }
}

async fn expanding(app: &mut crate::context::Fem2dApp, material: &str) {
    dispatch(app, Fem2dCommand::PatchMaterial(PatchMaterial { id: material.into(), field: "alpha".into(), value: "1.2e-5".into() })).await;
}

#[semio_framework_async_macros::async_test]
async fn add_thermal_load_adds_a_region_and_a_member_temperature_change_and_undo_removes_them_2d() {
    let mut app = fem2d_app();
    expanding(&mut app, "concrete").await;
    expanding(&mut app, "timber").await;
    let live = |app: &crate::context::Fem2dApp| app.snapshot_ref().load_cases.iter().find(|case| case.id == "live").expect("live").loads.clone();
    let before = live(&app).len();
    dispatch(&mut app, Fem2dCommand::AddThermalLoad(thermal(Some("r1"), None))).await;
    dispatch(&mut app, Fem2dCommand::AddThermalLoad(thermal(None, Some("e8")))).await;
    let loads = live(&app);
    assert!(matches!(&loads[before], FemLoad::Thermal { region_id, delta_t, .. } if region_id == "r1" && *delta_t == 30.0));
    assert!(matches!(&loads[before + 1], FemLoad::MemberThermal { element_id, delta_t, .. } if element_id == "e8" && *delta_t == 30.0));
    history_verb(&mut app, "undo").await;
    history_verb(&mut app, "undo").await;
    assert_eq!(live(&app).len(), before);
}

#[semio_framework_async_macros::async_test]
async fn add_thermal_load_refuses_a_material_without_alpha_a_bad_target_and_unknown_ids_2d() {
    let mut app = fem2d_app();
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddThermalLoad(thermal(Some("r1"), None))).await, "fem2d.thermal.alpha-zero");
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddThermalLoad(thermal(None, Some("e8")))).await, "fem2d.thermal.alpha-zero");
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddThermalLoad(thermal(None, None))).await, "fem2d.thermal.target");
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddThermalLoad(thermal(Some("r1"), Some("e8")))).await, "fem2d.thermal.target");
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddThermalLoad(thermal(Some("nowhere"), None))).await, "fem2d.reference.region-unknown");
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddThermalLoad(thermal(None, Some("nowhere")))).await, "fem2d.reference.element-unknown");
    expanding(&mut app, "concrete").await;
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddThermalLoad(AddThermalLoad { delta_t: -300.0, ..thermal(Some("r1"), None) })).await, "fem2d.load.invalid");
}
