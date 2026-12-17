//! 🛠️ Native face-mill replay and stock-volume conservation.
use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay,milling_face_placement_at,replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{Pose,ProcessMeasure,ProcessStep,ProcessWorkingScene,StepOrigin,Stock,StockMaterial,WorkingSolid};

/// 🧲️ Commits a certified full-width skim and leaves stock intact when vise custody is refused.
#[test]
fn face_mill_replays_a_conserved_steel_skim(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/milling-machine-face-mill.json")).unwrap();
    let number=|key:&str|fixture["settings"][key].as_f64().unwrap();
    let bounds=|value:&serde_json::Value|->[[f64;3];2]{serde_json::from_value(value.clone()).unwrap()};
    let stock=bounds(&fixture["stock"]);
    let table=bounds(&fixture["setup"]["table"]);
    let support=bounds(&fixture["setup"]["support"]);
    let low_jaw=bounds(&fixture["setup"]["jaws"][0]);
    let high_jaw=bounds(&fixture["setup"]["jaws"][1]);
    let travel=bounds(&fixture["setup"]["spindleTravel"]);
    let datum:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();
    for offset in [[0.,0.,0.],[8.2,-4.3,1.1]]{
        let shift=|point:[f64;3]|std::array::from_fn(|i|point[i]+offset[i]);
        let [lo,hi]=stock.map(shift);
        let dims:[f64;3]=std::array::from_fn(|i|hi[i]-lo[i]);
        let mut scene=ProcessWorkingScene{
            stock:Stock{id:"stock".into(),material:Some(StockMaterial::MildSteel),
                solid:WorkingSolid::Box{width:dims[0],depth:dims[1],height:dims[2]},
                pose:Pose{position:std::array::from_fn(|i|lo[i]+dims[i]/2.),..Pose::default()},..Stock::default()},
            steps:Vec::new(),
        };
        let request=ProcessMeasure::MillingMachineFaceMill{
            cutter_diameter:number("cutterDiameter"),cut_depth:number("cutDepth"),table_width:number("tableWidth"),
            table_depth:number("tableDepth"),maximum_pass_depth:number("maximumPassDepth"),minimum_overlap:number("minimumOverlap"),
            cutter_height:number("cutterHeight"),arbor_radius:number("arborRadius"),arbor_height:number("arborHeight"),
            entry_clearance:number("entryClearance"),retract_height:number("retractHeight"),feed_speed:number("feedSpeed"),
            retract_speed:number("retractSpeed"),spindle_hz:number("spindleHz"),inserts:number("inserts"),
            datum:shift(datum),table_min:shift(table[0]),table_max:shift(table[1]),support_min:shift(support[0]),support_max:shift(support[1]),
            jaw_low_min:shift(low_jaw[0]),jaw_low_max:shift(low_jaw[1]),jaw_high_min:shift(high_jaw[0]),jaw_high_max:shift(high_jaw[1]),
            travel_min:shift(travel[0]),travel_max:shift(travel[1]),jaws_locked:true,coolant_flow:true,chip_guard:true,
        };
        let (measure,plan)=milling_face_placement_at(&scene,0,"stock",request,shift(datum)).unwrap();
        assert_eq!(plan.lanes,3);
        assert_eq!(plan.pass_depths.len(),3);
        assert!((plan.volume_removed-0.0000792).abs()<1e-11);
        scene.steps.push(ProcessStep{id:"skim".into(),label:"Mill top face".into(),input:"stock".into(),enabled:true,
            origin:Some(StepOrigin{machine_id:"millingMachine".into(),capability_id:"faceMill".into()}),measure});
        let mut replay=ProcessKernelReplay::new();
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        tree.require_no_failure().unwrap();
        let mut leaves=tree.leaves();
        let output=leaves.next().unwrap();
        assert!(leaves.next().is_none());
        assert_eq!(output.member_id(),Some("stock"));
        assert!((output.volume-plan.volume_retained).abs()<1e-11);
        assert!((output.bounds()[1][2]-plan.retained[1][2]).abs()<1e-11);
        assert!(replay.kernel().validate_gate_sync(&output.handle).is_ok());
        let classify=|point|format!("{:?}",replay.kernel().classify_point_sync(&output.handle,point).unwrap());
        assert_eq!(classify([datum[0]+offset[0],datum[1]+offset[1],hi[2]-0.001]),"Outside");
        assert_eq!(classify([datum[0]+offset[0],datum[1]+offset[1],hi[2]-0.004]),"Inside");
        let ProcessMeasure::MillingMachineFaceMill{jaws_locked,..}=&mut scene.steps[0].measure else{unreachable!()};
        *jaws_locked=false;
        let failed=replay_tree(&mut replay,&scene,None).unwrap();
        assert!(failed.require_no_failure().is_err());
        assert_eq!(failed.leaves().next().unwrap().id,"stock");
    }
}
