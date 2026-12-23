use super::*;
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 8 }
}

fn pump<R>(work: u64, operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> R {
    semio_framework_job::OriginalRetirementPump::new().turn(work, u64::MAX, || Some(0), grant()).unwrap().with_effect(operation).unwrap().unwrap().0
}

fn key(handle: &DrawingHandle) -> [u8; 64] {
    handle.as_str().as_bytes().try_into().unwrap()
}

#[test]
fn pack_read_reaches_the_portable_stroked_rectangle_and_refuses_the_rest() {
    let mut store = DrawingStore::new();
    let rect = store.rect(0.0, 0.0, 30.0, 10.0).unwrap();
    let styled = store.set_stroke(&rect, StrokeStyle { color: [0.0, 0.0, 0.0, 1.0], width: 1.0, cap: LineCap::Butt, join: LineJoin::Miter, dash: Vec::new() }).unwrap();
    let dashed = store.set_stroke(&rect, StrokeStyle { color: [0.0, 0.0, 0.0, 1.0], width: 1.0, cap: LineCap::Butt, join: LineJoin::Miter, dash: vec![1.0; STROKE_DASH_CAPACITY + 1] }).unwrap();
    let circle = store.circle(0.0, 0.0, 1.0).unwrap();
    let mut states = Vec::new();
    for handle in [&styled, &dashed, &circle, &DrawingHandle("0".repeat(64))] {
        let mut read = None;
        pump(1, |effect| DrawingPackRead::admit(&key(handle), &mut read, effect)).result.unwrap();
        let mut read = read.unwrap();
        let (demand, work) = read.next_demand(&store, 0).unwrap();
        assert_eq!((demand, work), (DrawingPackRead::admit_demand(), 1));
        let step = pump(1, |effect| read.step(&store, effect)).result.unwrap();
        assert_eq!(step.progress().copied_items, 1);
        states.push((step.state, read.view().map(|view| encode_rectangle_projection(Some(view)))));
    }
    let wire = encode_rectangle_projection(store.rectangle_projection(&styled));
    assert_eq!(states[0], (DrawingReadState::Ready, Some(wire.clone())));
    assert_eq!(decode_rectangle_projection(&wire).unwrap().stroke.unwrap().color, [0.0, 0.0, 0.0, 1.0]);
    assert_eq!(states[1], (DrawingReadState::Unsupported, None));
    assert_eq!(states[2], (DrawingReadState::Unsupported, None));
    assert_eq!(states[3], (DrawingReadState::Absent, None));
}

fn read_text(store: &DrawingStore, handle: &DrawingHandle) -> (DrawingTextRead, DrawingReadState) {
    let mut read = None;
    pump(1, |effect| DrawingTextRead::admit(&key(handle), &mut read, effect)).result.unwrap();
    let mut read = read.unwrap();
    let state = pump(1, |effect| read.step(store, effect)).result.unwrap().state;
    (read, state)
}

#[test]
fn text_source_transfers_in_bounded_char_aligned_chunks_and_closes_empty() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../📝️text/🧪️tests/🔣️.json")).unwrap();
    let content = fixture["text"]["content"].as_str().unwrap();
    let mut store = DrawingStore::new();
    let text = store.text(10.0, 20.0, content, 14.0, DrawingFontFamily::NotoEmoji).unwrap();
    for body in fixture["chunks"].as_array().unwrap().iter().map(|chunk| chunk.as_u64().unwrap() as usize + 8) {
        let (mut read, state) = read_text(&store, &text);
        assert_eq!(state, DrawingReadState::Ready);
        let mut source = None;
        pump(1, |effect| read.take_source(&store, &mut source, effect)).result.unwrap();
        assert!(pump(1, |effect| read.take_source(&store, &mut source, effect)).result.is_err());
        let mut transfer = None;
        pump(1, |effect| DrawingTextTransfer::admit(&mut source, &mut transfer, effect)).result.unwrap();
        let mut transfer = transfer.unwrap();
        let mut turns = 0;
        loop {
            let (_, work) = transfer.next_demand(body, u64::MAX).unwrap();
            turns += 1;
            assert!(turns <= content.len() + 2);
            if pump(work, |effect| transfer.step(body, effect)).unwrap() {
                break;
            }
        }
        let mut output = None;
        pump(1, |effect| transfer.take(&mut output, effect)).result.unwrap().unwrap();
        let output = output.unwrap();
        assert_eq!((output.content.as_str(), output.owner, output.epoch, output.handle), (content, store.identity, store.epoch, key(&text)));
        assert_eq!((output.view.x, output.view.y, output.view.size, output.view.family), (10.0, 20.0, 14.0, DrawingFontFamily::NotoEmoji));
        transfer.begin_close();
        for _ in 0..64 {
            if transfer.terminal_is_empty() {
                break;
            }
            let _ = transfer.next_close_demand(body).unwrap();
            let work = transfer.next_close_work_demand(body).unwrap();
            if let RetainedWorkPoll::Complete(turn) = pump(work.max(1), |effect| transfer.close_step(body, effect)) {
                turn.result.unwrap();
            }
        }
        assert!(transfer.terminal_is_empty());
    }
}

#[test]
fn text_source_is_refused_after_the_store_epoch_moves() {
    let mut store = DrawingStore::new();
    let text = store.text(0.0, 0.0, "a", 12.0, DrawingFontFamily::Anta).unwrap();
    let (mut read, state) = read_text(&store, &text);
    assert_eq!(state, DrawingReadState::Ready);
    store.retain_sync(&std::collections::HashSet::new());
    let mut source = None;
    assert!(pump(1, |effect| read.take_source(&store, &mut source, effect)).result.is_err());
    assert!(source.is_none());
    assert_eq!(read_text(&store, &text).1, DrawingReadState::Absent);
}

#[test]
fn decimal_spells_every_magnitude() {
    for value in [0, 7, 10, 9_876_543_210, u64::MAX] {
        let mut out = None;
        pump(1, |effect| DrawingTextDecimal::write(value, &mut out, effect)).result.unwrap().unwrap();
        assert_eq!(out.unwrap().as_str(), value.to_string());
    }
}

#[test]
fn cap_join_and_dash_are_projected_and_other_shapes_are_not() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("🔣️rectangle.json")).unwrap();
    let mut store=DrawingStore::new(); let plain=store.rect(0.0,0.0,30.0,10.0).unwrap();
    for style in fixture["carriedStrokeGeometry"].as_array().unwrap() {
        let cap=match style["cap"].as_str().unwrap() {"butt"=>LineCap::Butt,"round"=>LineCap::Round,_=>LineCap::Square};
        let join=match style["join"].as_str().unwrap() {"miter"=>LineJoin::Miter,"round"=>LineJoin::Round,_=>LineJoin::Bevel};
        let dash: Vec<f64>=style["dash"].as_array().unwrap().iter().map(|length|length.as_f64().unwrap()).collect();
        let handle=store.set_stroke(&plain,StrokeStyle {color:[0.0,0.0,0.0,1.0],width:1.0,cap,join,dash:dash.clone()}).unwrap();
        let stroke=store.rectangle_projection(&handle).expect("portable rectangle").stroke.expect("stroke");
        assert_eq!((stroke.cap,stroke.join,stroke.dash.lengths()),(cap,join,dash.as_slice()));
    }
    for _ in fixture["refusedKinds"].as_array().unwrap() {
        let handle=store.circle(1.0,2.0,3.0).unwrap();
        assert_unsupported(&store,&handle);
    }
}

fn assert_unsupported(store:&DrawingStore,handle:&DrawingHandle) {
    let key: [u8;64]=handle.as_str().as_bytes().try_into().unwrap();
    let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:65536,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:256};
    let mut bank=EffectBank::new(Wallet::new(RetainedCloneGrant {maximum_items:16,maximum_copy_bytes:16*65536,..grant},1_000_000)); let mut read=None;
    let ((turn,actual),heap)=observe(||bank.run(grant,64,|effect|RetainedWorkPoll::Complete(DrawingPackRead::admit(&key,&mut read,effect))));
    let RetainedWorkPoll::Complete(turn)=turn else {panic!("admission pending")}; let progress=turn.result.unwrap().progress(); assert_eq!(actual.unwrap_or(0),heap.0); assert_eq!(bank.take_admitted(),Some(true)); bank.post(progress,grant,heap);
    let mut read=read.unwrap(); let mut unsupported=false;
    let short=RetainedCloneGrant {maximum_items:0,..grant};
    let ((turn,actual),heap)=observe(||bank.run(short,1,|effect|RetainedWorkPoll::Complete(read.step(store,effect))));
    let RetainedWorkPoll::Complete(turn)=turn else {panic!("denied read pending")}; let denied=turn.result.unwrap();
    assert_eq!((denied.state,denied.progress.copied_items,turn.work),(DrawingReadState::Progress,0,0)); assert_eq!((actual.unwrap_or(0),heap),(0,(0,0))); bank.post(denied.progress,short,heap);
    for _ in 0..10000 {
        let (_,work)=read.next_demand(store,grant.maximum_copy_bytes).unwrap();
        let ((turn,actual),heap)=observe(||bank.run(grant,work,|effect|RetainedWorkPoll::Complete(read.step(store,effect))));
        let RetainedWorkPoll::Complete(turn)=turn else {panic!("read pending")}; let step=turn.result.unwrap();
        assert_eq!(actual.unwrap_or(0),heap.0); assert_eq!(heap,(step.progress.retained_capacity_bytes,step.progress.released_bytes)); assert_eq!(bank.take_admitted(),Some(true)); bank.post(step.progress,grant,heap);
        if step.state==DrawingReadState::Unsupported {unsupported=true; break}
    }
    assert!(unsupported,"unrepresented stroke must complete as Unsupported");
}
