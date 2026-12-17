//! 🌀️ Exact depth-stopped concrete anchor bore law.
use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay, rotary_hammer_placement_at, replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, StepOrigin, Stock, StockMaterial, WorkingSolid};

/// 🪵️ Replays the stopped cylindrical and conical boundary and retains stock after a refused setup.
#[test]
fn rotary_hammer_replays_the_closed_bore_and_refuses_missing_extraction() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/rotary-hammer-anchor-hole.json")).unwrap();
    let number=|section:&str,key:&str|fixture[section][key].as_f64().unwrap();
    let stock:[[f64;3];2]=serde_json::from_value(fixture["stock"]["bounds"].clone()).unwrap();
    let datum:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();
    let table:[[f64;3];2]=serde_json::from_value(fixture["fixture"]["table"].clone()).unwrap();
    let clamp:[[f64;3];2]=serde_json::from_value(fixture["fixture"]["clamp"].clone()).unwrap();
    let depth=number("cut","depth");
    let radius=number("cut","radius");
    let tip=number("cut","tipLength");
    for offset in [[0.0,0.0,0.0],[4.1,-3.3,2.0]] {
        let shift=|point:[f64;3]|std::array::from_fn(|i|point[i]+offset[i]);
        let [lo,hi]=stock.map(shift);
        let dims:[f64;3]=std::array::from_fn(|i|hi[i]-lo[i]);
        let mut scene=ProcessWorkingScene {
            stock:Stock { id:"stock".into(), material:Some(StockMaterial::Concrete),
                solid:WorkingSolid::Box { width:dims[0],depth:dims[1],height:dims[2] },
                pose:Pose { position:std::array::from_fn(|i|(lo[i]+hi[i])*0.5),..Pose::default() }, ..Stock::default() },
            steps:Vec::new(),
        };
        let request=ProcessMeasure::RotaryHammerAnchorBore{
            radius:number("cut","radius"),
            depth:number("cut","depth"),
            tip_length:number("cut","tipLength"),
            max_drill_depth:number("machine","maxDrillDepth"),
            usable_bit_length:number("machine","usableBitLength"),
            stop_depth:number("machine","stopDepth"),
            approach:number("machine","approach"),
            minimum_web:number("machine","minimumWeb"),
            minimum_edge:number("machine","minimumEdge"),
            collar_radius:number("machine","collarRadius"),
            collar_height:number("machine","collarHeight"),
            guard_radius:number("machine","guardRadius"),
            guard_height:number("machine","guardHeight"),
            body_size:serde_json::from_value(fixture["machine"]["bodySize"].clone()).unwrap(),
            body_offset:serde_json::from_value(fixture["machine"]["bodyOffset"].clone()).unwrap(),
            datum:shift(datum),table_min:shift(table[0]),table_max:shift(table[1]),clamp_min:shift(clamp[0]),clamp_max:shift(clamp[1]),dust_extraction_confirmed:true,
        };
        let (measure,plan)=rotary_hammer_placement_at(&scene,0,"stock",request,shift(datum)).unwrap();
        let origin=Some(StepOrigin {machine_id:"rotaryHammer".into(),capability_id:"anchorHole".into()});
        scene.steps.push(ProcessStep {id:"slot".into(),label:"Rotary hammer anchor bore".into(),input:"stock".into(),enabled:true,origin,measure});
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
        assert_eq!(contains([x+radius*0.85,y,z-depth+tip*0.5]),"Inside");
        assert_eq!(contains([x,y,z-depth+tip*0.5]),"Outside");
        assert_eq!(contains([x,y,z-depth-tip]),"Inside");
        let ProcessMeasure::RotaryHammerAnchorBore {dust_extraction_confirmed,..}=&mut scene.steps[0].measure else { unreachable!() };
        *dust_extraction_confirmed=false;
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        assert!(tree.require_no_failure().is_err());
        assert_eq!(tree.leaves().next().unwrap().id,"stock");
    }
}
