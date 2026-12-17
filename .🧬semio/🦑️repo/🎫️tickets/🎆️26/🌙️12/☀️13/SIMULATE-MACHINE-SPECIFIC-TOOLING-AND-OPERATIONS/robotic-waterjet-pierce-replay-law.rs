//! 💧️ Closed tapered through-jet replay across certified stock translations.
use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay,replay_tree,waterjet_pierce_placement_at};
use semio_s_artifact_process_process3d_model::snapshot::{Pose,ProcessMeasure,ProcessStep,ProcessWorkingScene,StepOrigin,Stock,StockMaterial,WorkingSolid};

/// 🔬️ Checks the live tapered cross section, volume, member identity and capture refusal.
#[test]
fn robotic_waterjet_pierce_replays_calibrated_breakthrough(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/robotic-waterjet-pierce.json")).unwrap();
    let number=|key:&str|fixture["nozzle"][key].as_f64().unwrap();
    let bounds=|value:&serde_json::Value|->[[f64;3];2]{serde_json::from_value(value.clone()).unwrap()};
    let stock=bounds(&fixture["stock"]);
    let setup=&fixture["setup"];
    let point:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();
    for (row,offset,constant) in [("nominal",[0.,0.,0.],false),("translated",[14.,-8.,3.],false),("equal-radius-calibration",[2.,1.,-3.],true)] {
        let shift=|point:[f64;3]|std::array::from_fn(|i|point[i]+offset[i]);
        let [lo,hi]=stock.map(shift);
        let dims:[f64;3]=std::array::from_fn(|i|hi[i]-lo[i]);
        let [bed_min,bed_max]=bounds(&setup["bed"]).map(shift);
        let [catcher_min,catcher_max]=bounds(&setup["catcher"]).map(shift);
        let [left_support_min,left_support_max]=bounds(&setup["leftSupport"]).map(shift);
        let [right_support_min,right_support_max]=bounds(&setup["rightSupport"]).map(shift);
        let water_level=setup["waterLevel"].as_f64().unwrap()+offset[2];
        let mut scene=ProcessWorkingScene{
            stock:Stock{id:"stock".into(),material:Some(StockMaterial::MildSteel),
                solid:WorkingSolid::Box{width:dims[0],depth:dims[1],height:dims[2]},
                pose:Pose{position:std::array::from_fn(|i|lo[i]+dims[i]/2.),..Pose::default()},..Stock::default()},
            steps:Vec::new(),
        };
        let request=ProcessMeasure::RoboticWaterjetPierce{
            /* calibrated nozzle */
            datum:shift(point),axis:[0.,0.,-1.],bed_min,bed_max,catcher_min,catcher_max,
            left_support_min,left_support_max,right_support_min,right_support_max,water_level,
            caught:true,abrasive_ready:true,breakthrough_observed:true,
        };
        let mut request=request;
        let ProcessMeasure::RoboticWaterjetPierce{entry_radius,exit_radius,..}=&mut request else{unreachable!()};
        if constant{*exit_radius=*entry_radius;}
        assert!(waterjet_pierce_placement_at(&scene,0,"stock",request.clone(),[lo[0],lo[1],hi[2]]).is_err());
        let ([x,y,z],expected)=(shift(point),fixture["cases"].as_array().unwrap().iter().find(|c|c["id"]==row).unwrap()["reference"]["volume"].as_f64().unwrap());
        let (measure,plan,stock)=waterjet_pierce_placement_at(&scene,0,"stock",request,[x,y,z]).unwrap();
        assert!((plan.removed-expected).abs()<4e-14);
        assert!(stock[1][2]>stock[0][2]&&plan.cycles[0].pressure<plan.cycles[1].pressure);
        scene.steps.push(ProcessStep{id:"pierce".into(),label:"Pierce steel".into(),input:"stock".into(),enabled:true,
            origin:Some(StepOrigin{machine_id:"waterjet".into(),capability_id:"pierce".into()}),measure});
        let mut replay=ProcessKernelReplay::new();
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        tree.require_no_failure().unwrap();
        let mut leaves=tree.leaves();
        let output=leaves.next().unwrap();
        assert!(leaves.next().is_none());
        assert_eq!(output.member_id(),Some("stock"));
        assert!((output.volume-(dims.into_iter().product::<f64>()-expected)).abs()<4e-12);
        assert!(replay.kernel().validate_gate_sync(&output.handle).is_ok());
        let classify=|point|format!("{:?}",replay.kernel().classify_point_sync(&output.handle,point).unwrap());
        assert_eq!(classify([x,y,lo[2]+dims[2]*0.1]),"Outside");
        assert_eq!(classify([x+0.0013,y,hi[2]-dims[2]*0.1]),"Outside");
        assert_eq!(classify([x+0.0013,y,lo[2]+dims[2]*0.1]),if constant{"Outside"}else{"Inside"});
        let ProcessMeasure::RoboticWaterjetPierce{breakthrough_observed,..}=&mut scene.steps[0].measure else{unreachable!()};
        *breakthrough_observed=false;
        let refused=replay_tree(&mut replay,&scene,None).unwrap();
        assert!(refused.require_no_failure().is_err());
        let original=refused.leaves().next().unwrap();
        assert_eq!(original.id,"stock");
        assert!((original.volume-dims.into_iter().product::<f64>()).abs()<4e-12);
    }
}
