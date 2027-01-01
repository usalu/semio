//! 🧪️ Native rendering reads the same original row and string without allocating a numerical model.
use super::*;
#[test]
fn native_model_view_borrows_original_rows_without_allocation(){let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/📸️snapshot/🧳️state/🔣️.json")).unwrap();let state=crate::state::tests::receive::<EnergyModelState>(&law["model"]);let row=state.geometry.zones.get(0).unwrap();let original=row as*const StateZone;let name=row.name.as_ptr();let((count,volume),heap)=crate::state::tests::observe(||{let mut count=0;let mut volume=0.0;for _ in 0..1000{let view=state.read();assert_eq!(view.zones.get(0).unwrap()as*const StateZone,original);assert_eq!(view.zones.get(0).unwrap().name.as_ptr(),name);assert_eq!(view.name.as_ptr(),state.identity.name.as_ptr());for row in view.zones.iter(){count+=1;volume+=row.volume_m3;}}(count,volume)});assert_eq!(heap,(0,0));assert_eq!(count,1000*law["model"]["zones"].as_array().unwrap().len());assert_eq!(volume,1000.0*law["model"]["zones"][0]["volume_m3"].as_f64().unwrap());crate::state::tests::drain(state);}

#[test]
fn borrowed_model_view_renders_authored_window_shades() {
    let mut law: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/📸️snapshot/🧳️state/🔣️.json")).unwrap();
    law["model"]["surfaces"] = serde_json::json!([{"id":10,"name":"wall","zone_id":1,"class":"ExteriorWall","vertices_m":[[0,0,0],[4,0,0],[4,0,3],[0,0,3]],"construction_id":1,"outside_boundary_condition":"OutdoorAir","sun_exposed":true,"wind_exposed":true,"multiplier":1}]);
    law["model"]["fenestrations"] = serde_json::json!([{"id":20,"name":"window","surface_id":10,"u_value_w_m2k":1.0,"shgc":0.5,"vlt":0.5,"area_m2":3.0,"height_m":1.5,"sill_height_m":0.5,"frame_conductance_w_k":0.0,"divider_conductance_w_k":0.0,"overhang_depth_m":1.0,"overhang_offset_m":0.25,"fin_depth_m":0.5,"fin_offset_m":0.2,"glazing_construction_id":null,"vertices_m":[[1,0,0.5],[3,0,0.5],[3,0,2],[1,0,2]]}]);
    let state = crate::state::tests::receive::<EnergyModelState>(&law["model"]);
    let (meshes, instances) = semio_s_plugin_energy_engine_scene::energy_model_scene_parts(&state.read(), &Default::default());
    let meshes: serde_json::Value = serde_json::from_str(&meshes).unwrap();
    let instances: serde_json::Value = serde_json::from_str(&instances).unwrap();
    assert_eq!(meshes.as_array().unwrap().iter().filter(|row| row["id"].as_str().unwrap().starts_with("energy-window-shade-20-")).count(), 3);
    assert_eq!(instances.as_array().unwrap().iter().filter(|row| row["id"].as_str().unwrap().starts_with("energy-window-shade-20-") && row["disabled"] == true).count(), 3);
    crate::state::tests::drain(state);
}


#[test]
fn borrowed_model_view_renders_authored_door() {
    let mut law: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/📸️snapshot/🧳️state/🔣️.json")).unwrap();
    law["model"]["surfaces"] = serde_json::json!([{"id":10,"name":"wall","zone_id":1,"class":"ExteriorWall","vertices_m":[[0,0,0],[6,0,0],[6,0,3],[0,0,3]],"construction_id":1,"outside_boundary_condition":"OutdoorAir","sun_exposed":true,"wind_exposed":true,"multiplier":1}]);
    law["model"]["doors"] = serde_json::json!([{"id":30,"name":"door","surface_id":10,"construction_id":1,"area_m2":2.42,"height_m":2.2,"sill_height_m":0.0,"vertices_m":[[4.2,0,0],[5.3,0,0],[5.3,0,2.2],[4.2,0,2.2]]}]);
    let state = crate::state::tests::receive::<EnergyModelState>(&law["model"]);
    let (meshes, instances) = semio_s_plugin_energy_engine_scene::energy_model_scene_parts(&state.read(), &Default::default());
    let meshes: serde_json::Value = serde_json::from_str(&meshes).unwrap();
    let instances: serde_json::Value = serde_json::from_str(&instances).unwrap();
    assert!(meshes.as_array().unwrap().iter().any(|row| row["id"] == "energy-door-30"));
    assert!(instances.as_array().unwrap().iter().any(|row| row["id"] == "d30" && row["objectKind"] == "door"));
    crate::state::tests::drain(state);
}
