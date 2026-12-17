//! 🌀️ Exact closed capsule law for the workholding-certified CNC router.
use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay, cnc_router_slot_placement_at, replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, StepOrigin, Stock, StockMaterial, WorkingSolid};

/// 🪵️ Replays the blind capsule, the flat floor and the unchanged stock after a refused setup.
#[test]
fn cnc_slot_replays_the_closed_capsule_and_refuses_an_unconfirmed_bed() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/cnc-router-slot-route.json")).unwrap();
    let number=|section:&str,key:&str|fixture[section][key].as_f64().unwrap();
    let stock:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();
    let datum:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();
    let bed:[[f64;3];2]=serde_json::from_value(fixture["support"]["bed"].clone()).unwrap();
    let cups:[[f64;2];3]=serde_json::from_value(fixture["support"]["cups"].clone()).unwrap();
    let depth=number("cut","depth");
    let radius=number("cut","width")*0.5;
    for offset in [[0.0,0.0,0.0],[4.1,-3.3,2.0]] {
        let shift=|point:[f64;3]|std::array::from_fn(|i|point[i]+offset[i]);
        let shift_cup=|point:[f64;2]|[point[0]+offset[0],point[1]+offset[1]];
        let [lo,hi]=stock.map(shift);
        let dims:[f64;3]=std::array::from_fn(|i|hi[i]-lo[i]);
        let mut scene=ProcessWorkingScene {
            stock:Stock { id:"stock".into(), material:Some(StockMaterial::Timber),
                solid:WorkingSolid::Box { width:dims[0],depth:dims[1],height:dims[2] },
                pose:Pose { position:std::array::from_fn(|i|(lo[i]+hi[i])*0.5),..Pose::default() }, ..Stock::default() },
            steps:Vec::new(),
        };
        let request=ProcessMeasure::CncRouterSlotRoute{
            width:number("cut","width"),
            length:number("cut","length"),
            depth:number("cut","depth"),
            bed_width:number("machine","bedWidth"),
            bed_depth:number("machine","bedDepth"),
            flute_length:number("machine","fluteLength"),
            stroke:number("machine","stroke"),
            approach:number("machine","approach"),
            feed_travel:number("machine","feedTravel"),
            minimum_web:number("machine","minimumWeb"),
            minimum_edge:number("machine","minimumEdge"),
            spindle_radius:number("machine","spindleRadius"),
            spindle_height:number("machine","spindleHeight"),
            spindle_bottom_offset:number("machine","spindleBottomOffset"),
            head_size:serde_json::from_value(fixture["machine"]["headSize"].clone()).unwrap(),
            head_offset:serde_json::from_value(fixture["machine"]["headOffset"].clone()).unwrap(),
            cup_radius:number("machine","cupRadius"),
            datum:shift(datum), bed_min:shift(bed[0]), bed_max:shift(bed[1]),
            cup_one:shift_cup(cups[0]),cup_two:shift_cup(cups[1]),cup_three:shift_cup(cups[2]),vacuum_confirmed:true,
        };
        let (measure,plan)=cnc_router_slot_placement_at(&scene,0,"stock",request,shift(datum)).unwrap();
        let origin=Some(StepOrigin {machine_id:"cncRouter".into(),capability_id:"slotRoute".into()});
        scene.steps.push(ProcessStep {id:"slot".into(),label:"CNC slot".into(),input:"stock".into(),enabled:true,origin,measure});
        let mut replay=ProcessKernelReplay::new();
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        tree.require_no_failure().unwrap();
        let leaves:Vec<_>=tree.leaves().collect();
        assert_eq!(leaves.len(),1);
        let output=leaves[0];
        let volume=dims.into_iter().product::<f64>()-plan.removed_volume;
        assert!((output.volume-volume).abs()<1e-10);
        assert!(replay.kernel().validate_gate_sync(&output.handle).is_ok());
        let contains=|point|format!("{:?}",replay.kernel().classify_point_sync(&output.handle,point).unwrap());
        let [x,y,z]=shift(datum);
        assert_eq!(contains([x+radius*0.5,y,z-depth*0.5]),"Outside");
        assert_eq!(contains([x+radius*0.5,y+radius*0.95,z-depth*0.5]),"Inside");
        assert_eq!(contains([x+0.1,y,z-depth*1.5]),"Inside");
        let ProcessMeasure::CncRouterSlotRoute {vacuum_confirmed,..}=&mut scene.steps[0].measure else { unreachable!() };
        *vacuum_confirmed=false;
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        assert!(tree.require_no_failure().is_err());
        assert_eq!(tree.leaves().next().unwrap().id,"stock");
    }
}
