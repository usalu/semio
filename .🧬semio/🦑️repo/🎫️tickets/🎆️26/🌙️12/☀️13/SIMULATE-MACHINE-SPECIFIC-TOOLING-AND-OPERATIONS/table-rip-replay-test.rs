use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay,table_rip_placement_at,table_rip_rule_context,replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{Pose,ProcessMeasure,ProcessStep,ProcessWorkingScene,Stock,StockMaterial,WorkingSolid};

/// 🪚️ Fits and replays the neutral certified timber rip through exact two-piece outputs.
#[test]
fn table_rip_splits_certified_timber() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧫️cases/table-rip-cut.json")).unwrap();
    let row=&fixture["cases"][0];
    let min:[f64;3]=serde_json::from_value(row["stock"][0].clone()).unwrap();
    let max:[f64;3]=serde_json::from_value(row["stock"][1].clone()).unwrap();
    let [width,depth,height]=std::array::from_fn(|i|max[i]-min[i]);
    let setting=|key|row["tool"][key].as_f64().unwrap();
    let mut scene=ProcessWorkingScene { stock:Stock { id:"stock".into(),material:Some(StockMaterial::Timber),solid:WorkingSolid::Box {width,depth,height},pose:Pose {position:std::array::from_fn(|i|(min[i]+max[i])*0.5),..Pose::default()},..Stock::default() },steps:vec![] };
    let request=ProcessMeasure::TableRip {
            radius:setting("radius"),
            kerf:setting("kerf"),
            exposure:setting("exposure"),
            maximum_cut_height:setting("maximumCutHeight"),
            fence_capacity:setting("fenceCapacity"),
            max_travel:setting("maxTravel"),
            minimum_strip:setting("minimumStrip"),
            knife_thickness:setting("knifeThickness"),
            knife_gap:setting("knifeGap"),
            knife_length:setting("knifeLength"),
            guard_clearance:setting("guardClearance"),
            guard_thickness:setting("guardThickness"),
            fence_thickness:setting("fenceThickness"),
            slot_length:setting("slotLength"),
            slot_width:setting("slotWidth"),
            slot_clearance:setting("slotClearance"),
            knife_height:setting("knifeHeight"),
            table_length:setting("tableLength"),
            table_width:setting("tableWidth"),
            station:0.0,fence:0.0,feed:[0.0;2],
    };
    let pointer=[(min[0]+max[0])*0.5,row["station"].as_f64().unwrap(),max[2]];
    let (measure,plan)=table_rip_placement_at(&scene,0,"stock",request.clone(),pointer).unwrap();
    assert!((table_rip_rule_context(&plan).stock_height-height).abs()<1e-12);
    scene.steps.push(ProcessStep {id:"rip".into(),label:"Rip".into(),input:"stock".into(),enabled:true,origin:None,measure});
    let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();
    let pieces=tree.leaves().collect::<Vec<_>>();assert_eq!(pieces.len(),2);
    for (i,piece) in pieces.iter().enumerate(){assert_eq!(piece.declared_material(),Some(StockMaterial::Timber));assert!((piece.volume-row["expected"]["volumes"][i].as_f64().unwrap()).abs()<1e-12);}
    scene.steps.clear();scene.stock.material=Some(StockMaterial::Concrete);assert!(table_rip_placement_at(&scene,0,"stock",request.clone(),pointer).is_err());
    scene.stock.material=Some(StockMaterial::Timber);scene.stock.pose.angle=0.1;assert!(table_rip_placement_at(&scene,0,"stock",request,pointer).is_err());
}
