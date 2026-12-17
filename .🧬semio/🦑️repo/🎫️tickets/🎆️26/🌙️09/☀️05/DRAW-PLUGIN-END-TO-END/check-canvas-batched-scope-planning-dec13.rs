fn plan_case(raw:&str,batch:bool)->(Vec<Op>,RetainedCloneProgress,u128,usize) {
    let mut job=caller();
    let mut source=Some(serde_json::from_str::<Vec<CanvasLayer>>(raw).unwrap());
    let mut build=begin(&mut job,&mut source);
    let funded=RetainedCloneGrant { maximum_items:64,..TURN };
    let mut totals=RetainedCloneProgress::default();
    let mut work_units=0;
    for turns in 1..8192 {
        let (step,progress,actual,work)=original(&mut job,funded,|effect| {
            if batch { build.step_original_batch(effect) } else { build.step_original(effect) }
        });
        assert!(progress.fits(funded));
        if let Some(allocated)=actual { assert_eq!(allocated,progress.retained_capacity_bytes); }
        totals=totals.checked_add(progress).unwrap();
        work_units+=work;
        match step {
            CanvasScopeBuildStep::Pending => {}
            CanvasScopeBuildStep::Ready => {
                let ((layers,mut ops),_,_,_)=original(&mut job,TURN,|effect|Ok(build.take_ready_original(effect)?.unwrap()));
                let operations=(0..ops.len()).map(|index|ops.get(index).unwrap()).collect();
                let (closed,release,_,_)=original(&mut job,TURN,|effect|ops.close_original(effect));
                assert!(closed);
                assert_eq!(totals.retained_capacity_bytes,totals.released_bytes+release.released_bytes);
                drop(layers);
                job.retire(STOCK);
                return (operations,totals,work_units,turns);
            }
            CanvasScopeBuildStep::Rejected(error) => panic!("scope rejected: {error:?}"),
        }
    }
    panic!("scope did not finish")
}

#[test]
fn bounded_groups_preserve_single_step_operations_receipts_and_work() {
    let fixture=std::env::var("DRAW_GROUP_SCOPE_CASES").unwrap();
    let json:serde_json::Value=serde_json::from_str(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    let mut observed_batch_saving=false;
    for case in json["cases"].as_array().unwrap().iter().filter(|case|case.get("expected").is_some()) {
        let raw=case["layers"].to_string();
        let single=plan_case(&raw,false);
        let batch=plan_case(&raw,true);
        assert_eq!((&single.0,single.1,single.2),(&batch.0,batch.1,batch.2),"{}",case["name"]);
        let layers=serde_json::from_str::<Vec<CanvasLayer>>(&raw).unwrap();
        let labels=batch.0.iter().map(|operation|match *operation {
            Op::BeginGroup(at)=>{
                let group=&layers[at.layer].groups[at.depth];
                format!("+g:{}:{}:{}",group.id,group.opacity,group.blend_mode)
            }
            Op::EndGroup(at)=>format!("-g:{}",layers[at.layer].groups[at.depth].id),
            Op::BeginLayer(index)=>{
                let layer=&layers[index];
                format!("+l:{index}:{}:{}",layer.opacity.unwrap_or(1.0),layer.blend_mode.as_deref().unwrap_or("normal"))
            }
            Op::EndLayer(index)=>format!("-l:{index}"),
            Op::Paint(index)=>format!("p:{index}"),
        }).collect::<Vec<_>>();
        let expected=serde_json::from_value::<Vec<String>>(case["expected"].clone()).unwrap();
        assert_eq!(labels,expected,"{}",case["name"]);
        assert!(batch.3<=single.3);
        observed_batch_saving|=batch.3<single.3;
    }
    assert!(observed_batch_saving);
}
