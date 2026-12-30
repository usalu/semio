//! 🚪️ Independent mixed-opening scenes exercise both reference and retained mutation paths.
use super::*;
use semio_framework_value::{FromValue, ToValue};

fn surface(id: u64, ring: &serde_json::Value) -> serde_json::Value {
    serde_json::json!({"id":id,"name":"wall","zone_id":1,"class":"ExteriorWall","vertices_m":ring,"construction_id":1,"outside_boundary_condition":"OutdoorAir","sun_exposed":true,"wind_exposed":true,"multiplier":1})
}
fn opening(row: &serde_json::Value) -> serde_json::Value {
    let mut value = serde_json::json!({"id":row["id"],"name":"opening","surface_id":row["host"],"area_m2":row["areaM2"],"height_m":row["heightM"],"sill_height_m":row["sillHeightM"],"vertices_m":row["vertices"]});
    if row["kind"] == "door" { value["construction_id"] = 1.into(); }
    else { for (key, value2) in [("u_value_w_m2k",1.0),("shgc",0.5),("vlt",0.5),("frame_conductance_w_k",0.0),("divider_conductance_w_k",0.0),("overhang_depth_m",0.0),("overhang_offset_m",0.0),("fin_depth_m",0.0),("fin_offset_m",0.0)] { value[key] = value2.into(); } value["glazing_construction_id"] = serde_json::Value::Null; }
    value
}
fn document(scene: &serde_json::Value) -> serde_json::Value {
    let mut doc = fixture();
    let mut surfaces = vec![surface(10, &scene["host"])];
    if let Some(pairs) = scene.get("pairs").and_then(|v| v.as_array()) {
        for pair in pairs { let id=pair["id"].as_u64().unwrap(); let partner=pair["partner"].as_u64().unwrap();
            if !surfaces.iter().any(|s| s["id"] == id) { surfaces.push(surface(id, &scene["host"])); }
            if !surfaces.iter().any(|s| s["id"] == partner) { surfaces.push(surface(partner, &scene["host"])); }
            let boundary = crate::model::OutsideBoundary::Interzone(crate::model::EntityId(partner as u32));
            surfaces.iter_mut().find(|s| s["id"] == id).unwrap()["outside_boundary_condition"] = serde_json::from_str(&semio_framework_pack_json::to_json_string(&boundary.to_value())).unwrap();
        }
    }
    doc["model"]["surfaces"] = surfaces.into();
    for (field,kind) in [("fenestrations","window"),("doors","door")] {
        doc["model"][field] = scene["rows"].as_array().unwrap().iter().filter(|row| row["kind"] == kind).map(opening).collect::<Vec<_>>().into();
    }
    doc
}
fn payload(original: &serde_json::Value, candidate: &serde_json::Value) -> serde_json::Value {
    let rows = candidate["rows"].as_array().unwrap().iter().filter(|row| row["host"] == 10).filter_map(|row| {
        let prior = original["rows"].as_array().unwrap().iter().find(|p| p["kind"] == row["kind"] && p["id"] == row["id"] && p["host"] == row["host"]).unwrap();
        if prior == row { return None; }
        Some(serde_json::json!({"kind":row["kind"],"id":row["id"],"newVerticesM":row["vertices"],"newAreaM2":if prior["areaM2"] != row["areaM2"] {row["areaM2"].clone()} else {serde_json::Value::Null},"newHeightM":if prior["heightM"] != row["heightM"] {row["heightM"].clone()} else {serde_json::Value::Null},"newSillHeightM":if prior["sillHeightM"] != row["sillHeightM"] {row["sillHeightM"].clone()} else {serde_json::Value::Null}}))
    }).collect::<Vec<_>>();
    serde_json::json!({"id":10,"newVerticesM":candidate["host"],"apertures":rows})
}
fn run(case: &serde_json::Value, cut: Option<usize>, inverse_cut: Option<usize>) -> usize {
    let body=4096;
    let doc=document(&case["original"]); let changed_doc=document(&case["candidate"]); let input_json=payload(&case["original"],&case["candidate"]);
    let input_value=receive::<ReplaceSurfaceWithApertures>(&input_json);
    let mut direct=crate::snapshot::reference::EnergyModelSnapshot::default();
    direct.model=crate::model::Model::from_value(helpers::wire(&doc["model"])).unwrap();
    let cold=super::super::super::reference::validate(&input_value,&direct);
    assert_eq!(cold.is_ok(),case["accept"].as_bool().unwrap(),"reference: {}",case["name"]);
    let original=source(receive::<EnergyModelSnapshot>(&doc)); let input=source(input_value);
    let expected=receive::<EnergyModelSnapshot>(&changed_doc);
    let factory=semio_framework_value::factory::OwnedValueRetirementFactory::<Operation>::default();
    let context=RetainedMutationCloseContext { mutations:&factory };
    let mut owner=<ReplaceSurfaceWithApertures as RetainedMutationLeaf<EnergyModelSnapshot,Operation>>::Preparation::new();
    let mut turns=0; let mut ready=false;
    while turns < cut.unwrap_or(100000) {
        let demand=owner.decision_demand(input.borrow(),original.borrow(),body).unwrap(); let funded=grant(demand);
        for denied in denied_axes(funded,demand) { let (step,heap)=observe(|| owner.decide(input.borrow(),original.borrow(),body,denied).unwrap()); assert_eq!(step.progress(),RetainedCloneProgress::default()); assert_eq!(heap,(0,0)); assert_eq!(owner.decision_demand(input.borrow(),original.borrow(),body).unwrap(),demand); }
        let (step,heap)=observe(|| owner.decide(input.borrow(),original.borrow(),body,funded).unwrap()); assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes)); assert!(step.progress().fits(funded)); turns+=1;
        if matches!(step,RetainedMutationAdvance::Ready(_)) {ready=true;break;}
    }
    let mut diff=None; let mut inverse=None;
    if cut.is_none() {
        assert!(ready,"retained stalled: {}",case["name"]);
        match owner.take_decision() {
            RetainedMutationDecision::Refused(messages) => { assert!(cold.is_err(),"retained refused {}",case["name"]); drain(messages); }
            RetainedMutationDecision::Admitted(value,messages) => {
                assert!(cold.is_ok(),"retained admitted {}",case["name"]); drain(messages); let value=source(value);
                for turn in 0..100000 { if inverse_cut == Some(turn) {break;} let demand=owner.inverse_demand(input.borrow(),original.borrow(),value.borrow(),body).unwrap(); let funded=grant(demand);
                    for denied in denied_axes(funded,demand) { let (step,heap)=observe(|| owner.inverse(input.borrow(),original.borrow(),value.borrow(),body,denied).unwrap()); assert_eq!(step.progress(),RetainedCloneProgress::default()); assert_eq!(heap,(0,0)); }
                    let (step,heap)=observe(|| owner.inverse(input.borrow(),original.borrow(),value.borrow(),body,funded).unwrap()); assert!(step.progress().fits(funded)); assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes)); if matches!(step,RetainedMutationAdvance::Ready(_)) {break;} assert!(turn<99999,"inverse stalled"); }
                if inverse_cut.is_some() { diff=Some(value); } else {
                let undo=owner.take_inverse(); let mut post=project_post(original.borrow()); assert!(central_fragment(&value,original.borrow(),&mut post)); assert_eq!(&*post,&expected,"candidate: {}",case["name"]);
                if cold.unwrap() {
                    assert_eq!(undo.len(),1); let changed=source(post.into_inner()); let Operation::ReplaceSurfaceWithApertures(previous)=&undo[0]; let previous=source(previous.clone());
                    let mut back=<ReplaceSurfaceWithApertures as RetainedMutationLeaf<EnergyModelSnapshot,Operation>>::Preparation::new();
                    for turn in 0..100000 {let demand=back.decision_demand(previous.borrow(),changed.borrow(),body).unwrap(); let (step,heap)=observe(|| back.decide(previous.borrow(),changed.borrow(),body,grant(demand)).unwrap()); assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes)); if matches!(step,RetainedMutationAdvance::Ready(_)){break} assert!(turn<99999,"undo stalled");}
                    let RetainedMutationDecision::Admitted(back_diff,messages)=back.take_decision() else {panic!("undo refused")}; drain(messages); let back_diff=source(back_diff); let mut restored=project_post(changed.borrow()); assert!(central_fragment(&back_diff,changed.borrow(),&mut restored)); assert_eq!(&*restored,original.borrow().get(),"undo: {}",case["name"]);
                    let restored=source(restored.into_inner()); let mut redo=<ReplaceSurfaceWithApertures as RetainedMutationLeaf<EnergyModelSnapshot,Operation>>::Preparation::new();
                    for turn in 0..100000 {let demand=redo.decision_demand(input.borrow(),restored.borrow(),body).unwrap(); let (step,heap)=observe(|| redo.decide(input.borrow(),restored.borrow(),body,grant(demand)).unwrap()); assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes)); if matches!(step,RetainedMutationAdvance::Ready(_)){break} assert!(turn<99999,"redo stalled");}
                    let RetainedMutationDecision::Admitted(redo_diff,messages)=redo.take_decision() else {panic!("redo refused")}; drain(messages); let redo_diff=source(redo_diff); let mut replayed=project_post(restored.borrow()); assert!(central_fragment(&redo_diff,restored.borrow(),&mut replayed)); assert_eq!(&*replayed,&expected,"redo: {}",case["name"]); drain(replayed.into_inner());
                    redo.begin_close(); for turn in 0..100000 {if redo.terminal_is_empty(){break} let demand=redo.close_demand(context,body).unwrap();let (step,heap)=observe(||redo.close_step(context,grant(demand)).unwrap());assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));assert!(turn<99999,"redo close stalled");} assert!(redo.terminal_is_empty());drop(redo);drain(redo_diff);drain(restored); back.begin_close(); for turn in 0..100000 { if back.terminal_is_empty(){break} let demand=back.close_demand(context,body).unwrap(); let (step,heap)=observe(|| back.close_step(context,grant(demand)).unwrap()); assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes)); assert!(turn<99999,"undo close stalled"); } assert!(back.terminal_is_empty()); drop(back); drain(back_diff); drain(previous); drain(changed);
                } else { assert!(undo.is_empty()); drain(post.into_inner()); }
                diff=Some(value); inverse=Some(undo); }
            }
        }
    }
    owner.begin_close(); for turn in 0..100000 {if owner.terminal_is_empty(){break} let demand=owner.close_demand(context,body).unwrap();let funded=grant(demand); for denied in denied_axes(funded,demand){let (step,heap)=observe(||owner.close_step(context,denied).unwrap());assert_eq!(step.progress(),RetainedCloneProgress::default());assert_eq!(heap,(0,0));} let (step,heap)=observe(||owner.close_step(context,funded).unwrap());assert!(step.progress().fits(funded));assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));assert!(turn<99999,"close stalled");} assert!(owner.terminal_is_empty());drop(owner);
    if let Some(value)=inverse {drain(value)} if let Some(value)=diff {drain(value)} drain(expected);drain(input);drain(original); turns
}
#[test]
fn mixed_opening_reference_retained_and_custody_laws() {
    let data:serde_json::Value=serde_json::from_str(include_str!("🚪️.json")).unwrap();
    let cases=data["cases"].as_array().unwrap();
    for case in cases {run(case,None,None);}
    let representative=cases.iter().find(|c|c["name"]=="changed authored door and scalar supports inverse").unwrap();
    let turns=run(representative,None,None);
    for cut in [0,1,2,5,10,turns/4,turns/2,turns.saturating_sub(1)] {run(representative,Some(cut),None);}
    for cut in [0,1,2,5,10,20,50] {run(representative,None,Some(cut));}
}
