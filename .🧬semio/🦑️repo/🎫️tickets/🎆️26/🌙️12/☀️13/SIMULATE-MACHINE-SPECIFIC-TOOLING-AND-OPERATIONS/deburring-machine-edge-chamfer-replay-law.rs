//! 🔷️ Native chamfered section and selected exterior-edge law.
use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay,edge_chamfer_placement_at,replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{Pose,ProcessMeasure,ProcessStep,ProcessWorkingScene,StepOrigin,Stock,StockMaterial,WorkingSolid};

/// 🛞️ Replays each registered steel edge as a closed prism and retains the original when guarding is refused.
#[test]
fn deburring_chamfer_replays_all_four_exterior_edges(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/deburring-machine-edge-chamfer.json")).unwrap();
    let number=|key:&str|fixture["tool"][key].as_f64().unwrap();
    let bounds=|value:&serde_json::Value|->[[f64;3];2]{serde_json::from_value(value.clone()).unwrap()};
    let stock=bounds(&fixture["stock"]);
    let support=bounds(&fixture["fixture"]["support"]);
    let travel=bounds(&fixture["fixture"]["travel"]);
    for (point,axis,length,offset) in [
        ([0.05,0.0,0.008],[0.,-1.,0.],0.1,[0.,0.,0.]),
        ([0.05,0.08,0.008],[0.,1.,0.],0.1,[0.,0.,0.]),
        ([0.0,0.04,0.008],[-1.,0.,0.],0.08,[0.,0.,0.]),
        ([0.10,0.04,0.008],[1.,0.,0.],0.08,[8.,-3.,2.]),
    ]{
        let shift=|point:[f64;3]|std::array::from_fn(|i|point[i]+offset[i]);
        let [lo,hi]=stock.map(shift);
        let dims:[f64;3]=std::array::from_fn(|i|hi[i]-lo[i]);
        let mut scene=ProcessWorkingScene{
            stock:Stock{id:"stock".into(),material:Some(StockMaterial::MildSteel),
                solid:WorkingSolid::Box{width:dims[0],depth:dims[1],height:dims[2]},
                pose:Pose{position:std::array::from_fn(|i|lo[i]+dims[i]/2.),..Pose::default()},..Stock::default()},
            steps:Vec::new(),
        };
        let request=ProcessMeasure::DeburringMachineEdgeChamfer{
            chamfer_width:number("chamferWidth"),chamfer_depth:number("chamferDepth"),edge_length:length,
            face_radius:number("faceRadius"),face_thickness:number("faceThickness"),guard_radius:number("guardRadius"),
            guard_setback:number("guardSetback"),guard_depth:number("guardDepth"),entry_clearance:number("entryClearance"),
            minimum_tilt:number("minimumTilt"),maximum_tilt:number("maximumTilt"),feed_speed:number("feedSpeed"),spindle_hz:number("spindleHz"),
            datum:shift(point),outward_axis:axis,support_min:shift(support[0]),support_max:shift(support[1]),
            travel_min:shift(travel[0]),travel_max:shift(travel[1]),locked:true,guarded:true,extraction_confirmed:true,
        };
        assert!(edge_chamfer_placement_at(&scene,0,"stock",request.clone(),[lo[0],lo[1],hi[2]]).is_err());
        let (measure,plan)=edge_chamfer_placement_at(&scene,0,"stock",request,shift(point)).unwrap();
        let ProcessMeasure::DeburringMachineEdgeChamfer{outward_axis,..}=&measure else{unreachable!()};
        assert_eq!(*outward_axis,axis);
        assert!(plan.removed>0.0&&plan.seconds>0.0);
        scene.steps.push(ProcessStep{id:"chamfer".into(),label:"Break edge".into(),input:"stock".into(),enabled:true,
            origin:Some(StepOrigin{machine_id:"deburringMachine".into(),capability_id:"chamferEdge".into()}),measure});
        let mut replay=ProcessKernelReplay::new();
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        tree.require_no_failure().unwrap();
        let mut leaves=tree.leaves();
        let output=leaves.next().unwrap();
        assert!(leaves.next().is_none());
        assert_eq!(output.member_id(),Some("stock"));
        assert!((output.volume-plan.retained).abs()<1e-11);
        assert!(replay.kernel().validate_gate_sync(&output.handle).is_ok());
        let classify=|point|format!("{:?}",replay.kernel().classify_point_sync(&output.handle,point).unwrap());
        let edge=shift(point);
        assert_eq!(classify([edge[0]-0.00015*axis[0],edge[1]-0.00015*axis[1],hi[2]-0.0001]),"Outside");
        assert_eq!(classify([edge[0]-0.00015*axis[0],edge[1]-0.00015*axis[1],hi[2]-0.0015]),"Inside");
        let ProcessMeasure::DeburringMachineEdgeChamfer{guarded,..}=&mut scene.steps[0].measure else{unreachable!()};
        *guarded=false;
        let failed=replay_tree(&mut replay,&scene,None).unwrap();
        assert!(failed.require_no_failure().is_err());
        assert_eq!(failed.leaves().next().unwrap().id,"stock");
    }
}
