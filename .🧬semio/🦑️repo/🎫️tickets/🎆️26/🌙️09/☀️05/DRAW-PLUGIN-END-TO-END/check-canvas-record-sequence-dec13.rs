
use sequence::{CanvasRecordSequence, CanvasRecordSequenceFault, CanvasRecordSequencePoll as Poll, CanvasRecordSequenceStep as Step};
use semio_framework_value::{DslValue, RetainedWorkPoll};
use semio_framework_value::retirement::controlled::ControlledRetirement;

fn make_sequence(job: &mut OriginalJobFixtureCaller, input: String, layout: CanvasRecordLayout) -> CanvasRecordSequence {
    let identity=input.as_ptr();
    let mut original=Some(input);
    let short=RetainedCloneGrant { maximum_copy_bytes:0,..STOCK };
    job.turn(short,|cx| {
        let (pending,work)=cx.with_original_effect(short,|_,effect|CanvasRecordSequence::begin(&mut original,9,layout,128,effect))?.unwrap();
        assert!(pending?.is_none());
        assert_eq!(work,0);
        Ok(())
    }).unwrap();
    assert_eq!(original.as_ref().unwrap().as_ptr(),identity);
    let sequence=job.turn(STOCK,|cx| {
        let (result,work)=cx.with_original_effect(STOCK,|_,effect|CanvasRecordSequence::begin(&mut original,9,layout,128,effect))?.unwrap();
        let (sequence,progress)=result?.unwrap();
        receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;
        Ok(sequence)
    }).unwrap();
    assert!(original.is_none());
    sequence
}

fn undertake(job: &mut OriginalJobFixtureCaller, invoke: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Poll,ValueError>) -> Step {
    job.turn(STOCK,|cx| {
        let (turn,work)=cx.with_original_effect(STOCK,|_,effect|invoke(effect))?.unwrap();
        match turn? {
            Poll::Advance(step,progress) => {
                receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;
                Ok(step)
            }
            Poll::Retire(RetainedWorkPoll::Complete(turn)) => {
                assert_eq!(work,turn.work);
                receive_original_retained_work(cx,turn)?;
                Ok(Step::Pending)
            }
            Poll::Retire(_) => { assert_eq!(work,0); Ok(Step::Pending) }
        }
    }).unwrap()
}

fn close_sequence(job: &mut OriginalJobFixtureCaller, sequence: &mut CanvasRecordSequence) {
    sequence.begin_close();
    for _ in 0..10_000 {
        match undertake(job,|effect|sequence.close_step(effect)) {
            Step::Closed => return,
            Step::Pending => {},
            _ => panic!("a closing sequence must not offer or complete a frame"),
        }
    }
    panic!("sequence retirement stalled");
}

fn record_id(value: &ControlledRetirement<DslValue>) -> &str {
    let Some(DslValue::Object(entries))=value.original() else { panic!("record object"); };
    let DslValue::String(id)=&entries.iter().find(|(k,_)|k=="id").unwrap().1 else { panic!("record id"); };
    id
}

#[test]
fn accepts_entire_sequence_or_preserves_fault_and_original_owners() {
    for &(layout,text,ids,expected) in SEQUENCES {
        let mut job=caller();
        let mut sequence=make_sequence(&mut job,text.to_owned(),layout);
        let mut accept=|_|true;
        let mut control=NativeDecodeControl::new(STOCK.maximum_capacity_bytes,&mut accept);
        let mut received=Vec::new();
        let mut terminal="stalled";
        for _ in 0..10_000 {
            match undertake(&mut job,|effect|sequence.step(&mut control,effect)) {
                Step::PrivateRecord(record) => received.push(record),
                Step::Pending => {},
                Step::Complete => {terminal="complete";break;}
                Step::Fault(CanvasRecordSequenceFault::Framing(_)) => {terminal="framing";break;}
                Step::Fault(CanvasRecordSequenceFault::Grammar) => {terminal="grammar";break;}
                Step::Closed => panic!("unexpected close"),
            }
        }
        let actual:Vec<_>=received.iter().map(record_id).collect();
        assert_eq!((actual.as_slice(),terminal),(ids,expected),"{text}");
        for record in received { retire(&mut job,record); }
        close_sequence(&mut job,&mut sequence);
        job.retire(STOCK);
    }
}

#[test]
fn cancel_during_strict_parsing_retires_partial_owner_and_original_text() {
    for cut in [1,3,7,17,45] {
        let input=format!("[{{\"id\":\"a\",\"deep\":{}\"{}\"{}}}]", "[".repeat(20),"x".repeat(4096),"]".repeat(20));
        let mut job=caller();
        let mut sequence=make_sequence(&mut job,input,CanvasRecordLayout::LayerArray);
        let mut accept=|_|true;
        let mut control=NativeDecodeControl::new(STOCK.maximum_capacity_bytes,&mut accept);
        for _ in 0..cut {
            assert!(matches!(undertake(&mut job,|effect|sequence.step(&mut control,effect)),Step::Pending));
        }
        close_sequence(&mut job,&mut sequence);
        job.retire(STOCK);
    }
}

#[test]
fn repeated_short_records_measure_work_and_retirement_turns() {
    const RECORDS:usize=128;
    let input=r#"{"id":"path","kind":"vector","visible":true}"#.repeat(RECORDS);
    let mut job=caller();
    let mut sequence=make_sequence(&mut job,input,CanvasRecordLayout::SnapshotPage);
    let mut accept=|_|true;
    let mut control=NativeDecodeControl::new(STOCK.maximum_capacity_bytes,&mut accept);
    let mut turns=0;
    let mut admitted=0;
    let mut allocation=0;
    loop {
        turns+=1;
        assert!(turns<=32768);
        let step=undertake(&mut job,|effect|sequence.step(&mut control,effect));
        allocation+=job.receipt().retained_capacity_bytes;
        match step {
            Step::PrivateRecord(record) => {
                assert_eq!(record_id(&record),"path");
                admitted+=1;
                retire(&mut job,record);
            }
            Step::Pending => {}
            Step::Complete => break,
            _ => panic!("a valid repeated stream must reach EOF"),
        }
    }
    assert_eq!(admitted,RECORDS);
    close_sequence(&mut job,&mut sequence);
    job.retire(STOCK);
    println!("PROFILE record_count={RECORDS} sequence_turns={turns} sequence_capacity_bytes={allocation}");
}
