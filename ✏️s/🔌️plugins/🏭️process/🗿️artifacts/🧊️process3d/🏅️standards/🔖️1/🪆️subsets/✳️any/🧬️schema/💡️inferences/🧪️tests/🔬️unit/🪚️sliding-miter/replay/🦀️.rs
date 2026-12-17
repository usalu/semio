use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay,replay_tree,sliding_miter_placement_at,sliding_miter_rule_context};
use semio_s_artifact_process_process3d_model::snapshot::{Pose,ProcessMeasure,ProcessStep,ProcessWorkingScene,Stock,StockMaterial,WorkingSolid};

/// 🪚️ Replays each exact sloped remainder on the real BRep gate.
#[test]
fn sliding_miter_certified_timber_has_two_valid_closed_sections(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧫️cases/sliding-miter-cut.json")).unwrap();let row=&fixture["cases"][0];
 let [lo,hi]:[[f64;3];2]=serde_json::from_value(row["stock"].clone()).unwrap();let [width,depth,height]=std::array::from_fn(|i|hi[i]-lo[i]);let setting=|key|row["tool"][key].as_f64().unwrap();
 let mut scene=ProcessWorkingScene{stock:Stock{id:"stock".into(),material:Some(StockMaterial::Timber),solid:WorkingSolid::Box {width,depth,height},pose:Pose{position:std::array::from_fn(|i|(lo[i]+hi[i])*0.5),..Pose::default()},..Stock::default()},steps:vec![]};
 let request=ProcessMeasure::SlidingMiter{radius:setting("radius"),kerf:setting("kerf"),max_cut_depth:setting("maxCutDepth"),max_cut_width:setting("maxCutWidth"),max_miter_angle:setting("maxMiterAngle"),slide_travel:setting("slideTravel"),arm_length:setting("armLength"),pivot_height:setting("pivotHeight"),lower_angle:setting("lowerAngle"),raise_angle:setting("raiseAngle"),min_clamp:setting("minClamp"),min_offcut:setting("minOffcut"),blade_clearance:setting("bladeClearance"),guard_thickness:setting("guardThickness"),guard_clearance:setting("guardClearance"),fence_thickness:setting("fenceThickness"),fence_height:setting("fenceHeight"),arm_width:setting("armWidth"),bed_length:setting("bedLength"),bed_width:setting("bedWidth"),slot_length:setting("slotLength"),slot_width:setting("slotWidth"),slot_clearance:setting("slotClearance"),fence_opening:setting("fenceOpening"),clamp_size:serde_json::from_value(row["tool"]["clampSize"].clone()).unwrap(),station:0.0,fence:0.0,angle:0.0,feed:[0.0;2]};
 let angle=row["angle"].as_f64().unwrap();let pointer=[row["station"].as_f64().unwrap(),(lo[1]+hi[1])*0.5,hi[2]];
 let (measure,plan)=sliding_miter_placement_at(&scene,0,"stock",request.clone(),pointer,angle).unwrap();assert!((sliding_miter_rule_context(&plan).stock_height-height).abs()<1e-12);
 for (i,v) in plan.volumes.into_iter().enumerate(){assert!((v-row["expected"]["volumes"][i].as_f64().unwrap()).abs()<1e-12);}
 scene.steps.push(ProcessStep{id:"miter".into(),label:"Miter".into(),input:"stock".into(),enabled:true,origin:None,measure});
 let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let pieces=tree.leaves().collect::<Vec<_>>();assert_eq!(pieces.len(),2);
 for (i,piece) in pieces.iter().enumerate(){assert_eq!(piece.declared_material(),Some(StockMaterial::Timber));assert!((piece.volume-plan.volumes[i]).abs()<1e-10);}
 scene.steps.clear();scene.stock.material=Some(StockMaterial::Concrete);assert!(sliding_miter_placement_at(&scene,0,"stock",request.clone(),pointer,angle).is_err());
 scene.stock.material=Some(StockMaterial::Timber);scene.stock.pose.angle=0.1;assert!(sliding_miter_placement_at(&scene,0,"stock",request,pointer,angle).is_err());
}
