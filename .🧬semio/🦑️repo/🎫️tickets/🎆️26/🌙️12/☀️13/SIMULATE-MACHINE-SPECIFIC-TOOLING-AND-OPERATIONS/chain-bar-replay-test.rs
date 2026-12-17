use semio_s_artifact_process_process3d_inferences::{
    ProcessKernelReplay, chain_crosscut_placement_at, chain_crosscut_rule_context, replay_tree,
};
use semio_s_artifact_process_process3d_model::snapshot::{
    ChainBarFamily, Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, Stock, StockMaterial, WorkingSolid,
};

/// 🔗️ Replays each installed chain family through its certified workpiece using the real bar reach.
#[test]
fn chain_bars_split_certified_timber_and_concrete() {
    let contract:serde_json::Value=serde_json::from_str(include_str!("../../../🧫️cases/chain-saw-square-cut.json")).unwrap();
    for row in contract["cases"].as_array().unwrap().iter().filter(|row|row["accept"].as_bool()==Some(true)) {
        let cutter=&row["tool"];
        let setting=|key|cutter[key].as_f64().unwrap();
        let diamond=row["family"]=="diamond";
        let (material,family,wrong)=if diamond {
            (StockMaterial::Concrete,ChainBarFamily::DiamondConcrete,StockMaterial::Timber)
        } else {
            (StockMaterial::Timber,ChainBarFamily::Timber,StockMaterial::Concrete)
        };
        let pick=row["station"].as_f64().unwrap();
        let min:[f64;3]=serde_json::from_value(row["stock"]["min"].clone()).unwrap();
        let max:[f64;3]=serde_json::from_value(row["stock"]["max"].clone()).unwrap();
        let [width,depth,height]=std::array::from_fn(|axis|max[axis]-min[axis]);
        let mut scene=ProcessWorkingScene {
            stock: Stock {
                id:"stock".into(),
                material:Some(material),
                solid:WorkingSolid::Box {width,depth,height},
                pose:Pose {position:std::array::from_fn(|axis|min[axis]+(max[axis]-min[axis])*0.5),..Pose::default()},
                ..Stock::default()
            },
            steps:vec![],
        };
        let request=ProcessMeasure::ChainBarCrosscut {
            family,
            kerf:setting("kerf"),
            bar_length:setting("barLength"),
            max_cut_depth:setting("maxCutDepth"),
            bar_width:setting("barWidth"),
            nose_radius:setting("noseRadius"),
            upper_clearance:setting("upperClearance"),
            lower_clearance:setting("lowerClearance"),
            housing:serde_json::from_value(cutter["housing"].clone()).unwrap(),
            handle:serde_json::from_value(cutter["handle"].clone()).unwrap(),
            station:0.0,feed:[0.0;2],
        };
        let pointer=[min[0]+width*0.5,pick,max[2]];
        let (measure,plan)=chain_crosscut_placement_at(&scene,0,"stock",request.clone(),pointer).unwrap();
        assert!((chain_crosscut_rule_context(&plan).stock_height-height).abs()<1e-12);
        assert!(plan.nose_envelope[0][2]<min[2]-setting("lowerClearance"));
        scene.steps.push(ProcessStep {id:"cut".into(),label:"Chain cut".into(),input:"stock".into(),enabled:true,origin:None,measure});
        let mut replay=ProcessKernelReplay::new();
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        tree.require_no_failure().unwrap();
        let pieces=tree.leaves().collect::<Vec<_>>();
        assert_eq!(pieces.len(),2);
        for (index,piece) in pieces.iter().enumerate() {
            assert_eq!(piece.declared_material(),Some(material));
            let expected=row["expected"]["volumes"][index].as_f64().unwrap();
            assert!((piece.volume-expected).abs()<1e-12);
        }

        scene.steps.clear();
        scene.stock.material=Some(wrong);
        assert!(chain_crosscut_placement_at(&scene,0,"stock",request.clone(),pointer).is_err());
        scene.stock.material=Some(material);
        scene.stock.pose.angle=0.1;
        assert!(chain_crosscut_placement_at(&scene,0,"stock",request,pointer).is_err());
    }
}
