use super::*;
use semio_framework_value::RetainedWorkPoll;
use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};

#[test]
fn source_read_is_funded_and_retains_its_exact_styled_rectangle_after_prune() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️rectangle.json")).unwrap();
    let mut store=DrawingStore::new();
    let plain=store.rect(0.0,0.0,30.0,10.0).unwrap();
    let handle=store.set_stroke(&plain, StrokeStyle { color:[0.0,0.0,0.0,1.0], width:1.0, cap:LineCap::Butt, join:LineJoin::Miter, dash:Vec::new() }).unwrap();
    let key: [u8;64] = handle.as_str().as_bytes().try_into().unwrap();
    let grant=RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:65536, maximum_capacity_bytes:0, maximum_release_bytes:0, maximum_depth:256 };
    let mut bank=EffectBank::new(Wallet::new(grant,1_000_000));
    let mut read=None;
    let ((turn,actual),heap)=observe(||bank.run(grant,64,|effect| RetainedWorkPoll::Complete(DrawingPackRead::admit(&key,&mut read,effect))));
    let RetainedWorkPoll::Complete(turn)=turn else { panic!("admission pending") };
    let progress=turn.result.unwrap().progress();
    assert_eq!(actual.unwrap_or(0),heap.0); assert_eq!(heap,(progress.retained_capacity_bytes,progress.released_bytes)); bank.post(progress,grant,heap);
    let mut read=read.unwrap();
    let short=RetainedCloneGrant { maximum_items:0, ..grant };
    let ((turn,actual),heap)=observe(||bank.run(short,1,|effect| RetainedWorkPoll::Complete(read.step(&store,effect))));
    let RetainedWorkPoll::Complete(turn)=turn else { panic!("denied read pending") };
    let denied=turn.result.unwrap();
    assert_eq!(denied.state,DrawingReadState::Progress); assert_eq!(denied.progress.copied_items,0); assert_eq!(turn.work,0);
    assert_eq!(actual.unwrap_or(0),0); assert_eq!(heap,(0,0)); bank.post(denied.progress,short,heap);
    for _ in 0..10000 {
        let (_, work)=read.next_demand(&store,grant.maximum_copy_bytes).unwrap();
        let ((turn,actual),heap)=observe(||bank.run(grant,work,|effect| RetainedWorkPoll::Complete(read.step(&store,effect))));
        let RetainedWorkPoll::Complete(turn)=turn else { panic!("read pending") };
        let step=turn.result.unwrap();
        assert_eq!(actual.unwrap_or(0),heap.0); assert_eq!(heap,(step.progress.retained_capacity_bytes,step.progress.released_bytes)); bank.post(step.progress,grant,heap);
        if step.state==DrawingReadState::Ready {break}
    }
    let mut stale=None;
    let ((turn,actual),heap)=observe(||bank.run(grant,64,|effect| RetainedWorkPoll::Complete(DrawingPackRead::admit(&key,&mut stale,effect))));
    let RetainedWorkPoll::Complete(turn)=turn else { panic!("second admission pending") };
    let progress=turn.result.unwrap().progress(); assert_eq!(actual.unwrap_or(0),heap.0); bank.post(progress,grant,heap);
    let mut stale=stale.unwrap();
    let ((turn,actual),heap)=observe(||bank.run(grant,1,|effect| RetainedWorkPoll::Complete(stale.step(&store,effect))));
    let RetainedWorkPoll::Complete(turn)=turn else { panic!("source bind pending") };
    let bound=turn.result.unwrap(); assert_eq!(bound.state,DrawingReadState::Progress); assert_eq!(actual.unwrap_or(0),heap.0); bank.post(bound.progress,grant,heap);
    store.circle(1.0,2.0,3.0).unwrap();
    assert!(stale.next_demand(&store,grant.maximum_copy_bytes).is_err());
    store.retain_sync(&std::collections::HashSet::new());
    let mut view=None;
    let ((turn,actual),heap)=observe(||bank.run(grant,1,|effect| RetainedWorkPoll::Complete(read.take_view(&mut view,effect))));
    let RetainedWorkPoll::Complete(turn)=turn else { panic!("handback pending") };
    let progress=turn.result.unwrap().expect("funded handback");
    assert_eq!(actual.unwrap_or(0),heap.0); assert_eq!(heap,(progress.retained_capacity_bytes,progress.released_bytes)); bank.post(progress,grant,heap);
    let view=view.unwrap(); let stroke=view.stroke.unwrap();
    assert_eq!(view.width,fixture["node"]["width"].as_f64().unwrap()); assert_eq!(view.height,fixture["node"]["height"].as_f64().unwrap());
    assert_eq!(view.transform,[1.0,0.0,0.0,1.0,0.0,0.0]); assert_eq!(view.opacity,1.0);
    assert_eq!(stroke.color,[0.0,0.0,0.0,1.0]); assert_eq!(stroke.width,1.0); assert_eq!(stroke.cap,LineCap::Butt); assert_eq!(stroke.join,LineJoin::Miter);
}

#[test]
fn unrepresented_svg_stroke_geometry_is_not_projected() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("🔣️rectangle.json")).unwrap();
    let mut store=DrawingStore::new(); let plain=store.rect(0.0,0.0,30.0,10.0).unwrap();
    for style in fixture["refusedStrokeGeometry"].as_array().unwrap() {
        let cap=match style["cap"].as_str().unwrap() {"butt"=>LineCap::Butt,"round"=>LineCap::Round,_=>LineCap::Square};
        let join=match style["join"].as_str().unwrap() {"miter"=>LineJoin::Miter,"round"=>LineJoin::Round,_=>LineJoin::Bevel};
        let handle=store.set_stroke(&plain,StrokeStyle {color:[0.0,0.0,0.0,1.0],width:1.0,cap,join,dash:Vec::new()}).unwrap();
        assert!(store.packs.get(handle.as_str()).unwrap().rectangle.is_none());
        assert_unsupported(&store,&handle);
    }
    for _ in fixture["refusedKinds"].as_array().unwrap() {
        let handle=store.circle(1.0,2.0,3.0).unwrap();
        assert_unsupported(&store,&handle);
    }
}

fn assert_unsupported(store:&DrawingStore,handle:&DrawingHandle) {
    let key: [u8;64]=handle.as_str().as_bytes().try_into().unwrap();
    let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:65536,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:256};
    let mut bank=EffectBank::new(Wallet::new(grant,1_000_000)); let mut read=None;
    let ((turn,actual),heap)=observe(||bank.run(grant,64,|effect|RetainedWorkPoll::Complete(DrawingPackRead::admit(&key,&mut read,effect))));
    let RetainedWorkPoll::Complete(turn)=turn else {panic!("admission pending")}; let progress=turn.result.unwrap().progress(); assert_eq!(actual.unwrap_or(0),heap.0); bank.post(progress,grant,heap);
    let mut read=read.unwrap(); let mut unsupported=false;
    for _ in 0..10000 {
        let (_,work)=read.next_demand(store,grant.maximum_copy_bytes).unwrap();
        let ((turn,actual),heap)=observe(||bank.run(grant,work,|effect|RetainedWorkPoll::Complete(read.step(store,effect))));
        let RetainedWorkPoll::Complete(turn)=turn else {panic!("read pending")}; let step=turn.result.unwrap();
        assert_eq!(actual.unwrap_or(0),heap.0); assert_eq!(heap,(step.progress.retained_capacity_bytes,step.progress.released_bytes)); bank.post(step.progress,grant,heap);
        if step.state==DrawingReadState::Unsupported {unsupported=true; break}
    }
    assert!(unsupported,"unrepresented stroke must complete as Unsupported");
}
