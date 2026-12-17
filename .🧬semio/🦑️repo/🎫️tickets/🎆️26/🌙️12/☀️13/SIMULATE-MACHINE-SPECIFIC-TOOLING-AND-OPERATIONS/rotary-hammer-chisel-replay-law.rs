//! 🪨️ Native closed flat-chisel groove and containment law.
use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay,rotary_chisel_placement_at,replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{Pose,ProcessMeasure,ProcessStep,ProcessWorkingScene,StepOrigin,Stock,StockMaterial,WorkingSolid};

/// 🔨️ Commits distinct percussive hits while retaining both end walls and the web.
#[test]
fn rotary_chisel_retains_the_bottom_and_both_end_walls(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/rotary-hammer-chisel-channel.json")).unwrap();
    let number=|key:&str|fixture["tool"][key].as_f64().unwrap();
    let vector=|value:&serde_json::Value|-> [f64;3] {serde_json::from_value(value.clone()).unwrap()};
    let stock:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();
    let platform:[[f64;3];2]=serde_json::from_value(fixture["support"]["platform"].clone()).unwrap();
    let start=vector(&fixture["start"]);
    let end=vector(&fixture["end"]);
    for offset in [[0.,0.,0.],[7.2,-5.7,1.2]]{
        let shift=|point:[f64;3]|std::array::from_fn(|i|point[i]+offset[i]);
        let [lo,hi]=stock.map(shift);
        let dims:[f64;3]=std::array::from_fn(|i|hi[i]-lo[i]);
        let mut scene=ProcessWorkingScene{
            stock:Stock{id:"stock".into(),material:Some(StockMaterial::Concrete),
                solid:WorkingSolid::Box{width:dims[0],depth:dims[1],height:dims[2]},
                pose:Pose{position:std::array::from_fn(|i|lo[i]+dims[i]/2.),..Pose::default()},..Stock::default()},
            steps:Vec::new(),
        };
        let request=ProcessMeasure::RotaryHammerChiselChannel{
            slot_width:number("slotWidth"),slot_length:number("slotLength"),slot_depth:number("slotDepth"),
            blade_thickness:number("bladeThickness"),wedge_height:number("wedgeHeight"),shank_radius:number("shankRadius"),
            usable_length:number("usableLength"),max_strike_depth:number("maxStrikeDepth"),strike_pitch:number("strikePitch"),
            feed_travel:number("feedTravel"),minimum_web:number("minimumWeb"),minimum_edge:number("minimumEdge"),
            approach:number("approach"),guard_radius:number("guardRadius"),guard_height:number("guardHeight"),
            body_size:vector(&fixture["tool"]["bodySize"]),body_offset:vector(&fixture["tool"]["bodyOffset"]),
            start:shift(start),end:shift(end),axis:[0.,0.,-1.],platform_min:shift(platform[0]),platform_max:shift(platform[1]),
            supported:true,extraction_confirmed:true,
        };
        let (measure,plan)=rotary_chisel_placement_at(&scene,0,"stock",request,shift(start)).unwrap();
        assert_eq!(plan.strikes,300);
        assert_eq!(plan.strokes.len(),plan.strikes);
        assert!((plan.removed-0.00027).abs()<1e-12);
        scene.steps.push(ProcessStep{id:"chisel".into(),label:"Chisel channel".into(),input:"stock".into(),enabled:true,
            origin:Some(StepOrigin{machine_id:"rotaryHammer".into(),capability_id:"chiselChannel".into()}),measure});
        let mut replay=ProcessKernelReplay::new();
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        tree.require_no_failure().unwrap();
        let mut leaves=tree.leaves();
        let output=leaves.next().unwrap();
        assert!(leaves.next().is_none());
        assert!((output.volume-plan.remaining).abs()<1e-10);
        assert!(replay.kernel().validate_gate_sync(&output.handle).is_ok());
        let classify=|point|format!("{:?}",replay.kernel().classify_point_sync(&output.handle,point).unwrap());
        let x=(plan.start[0]+plan.end[0])/2.;
        let y=plan.start[1];
        assert_eq!(classify([x,y,hi[2]-0.015]),"Outside");
        assert_eq!(classify([x,y,hi[2]-0.04]),"Inside");
        assert_eq!(classify([plan.start[0]-0.01,y,hi[2]-0.015]),"Inside");
        assert_eq!(classify([plan.end[0]+0.01,y,hi[2]-0.015]),"Inside");
        assert_eq!(classify([x,y+0.02,hi[2]-0.015]),"Inside");
        let ProcessMeasure::RotaryHammerChiselChannel{extraction_confirmed,..}=&mut scene.steps[0].measure else{unreachable!()};
        *extraction_confirmed=false;
        let failed=replay_tree(&mut replay,&scene,None).unwrap();
        assert!(failed.require_no_failure().is_err());
        assert_eq!(failed.leaves().next().unwrap().id,"stock");
    }
}
