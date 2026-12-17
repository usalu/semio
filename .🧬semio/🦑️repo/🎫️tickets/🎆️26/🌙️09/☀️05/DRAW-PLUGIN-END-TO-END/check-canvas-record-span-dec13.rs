
use cursor::{CanvasRecordCursor, CanvasRecordFault, CanvasRecordLayout, CanvasRecordStep};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant, receive_original_retained_work};
use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome};
const STOCK:RetainedCloneGrant=RetainedCloneGrant {
    maximum_items:65536,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<22,maximum_release_bytes:1<<22,maximum_depth:128,
};
const SCAN:RetainedCloneGrant=RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:128 };
fn caller()->OriginalJobFixtureCaller {
    OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<20)
}
fn step(caller:&mut OriginalJobFixtureCaller, cursor:&mut CanvasRecordCursor, source:&[u8], epoch:u64, grant:RetainedCloneGrant)->(CanvasRecordStep,u128){
    caller.turn(grant, |cx| {
        let Some((result,work))=cx.with_original_effect(grant,|_,effect|cursor.step(epoch,source,effect))? else {
            return Ok((CanvasRecordStep::Pending,0));
        };
        let (step,receipt)=result?;
        receive_original_retained_work::<semio_framework_value::ValueError>(cx,RetainedWorkOutcome { result:Ok(RetainedCloneStep::Progress(receipt)),work })?;
        Ok((step,work))
    }).unwrap()
}

#[test]
fn language_neutral_record_spans() {
    for &(label,packed,depth,input,expected,final_state) in CASES {
        let mut caller=caller();
        let kind=if packed {CanvasRecordLayout::SnapshotPage} else {CanvasRecordLayout::LayerArray};
        let mut cursor=CanvasRecordCursor::new(kind,7,input.len(),depth);
        let mut records=Vec::new();
        let mut terminal="pending";
        for _ in 0..(input.len()+4) {
            let (polled,work)=step(&mut caller,&mut cursor,input.as_bytes(),7,SCAN);
            assert!(work<=1024);
            match polled {
                CanvasRecordStep::Pending=>{},
                CanvasRecordStep::Record(span)=>{
                    assert!(span.from_source(8,input.as_bytes()).is_none());
                    records.push(std::str::from_utf8(span.from_source(7,input.as_bytes()).unwrap()).unwrap());
                }
                CanvasRecordStep::Complete=>{terminal="complete";break;}
                CanvasRecordStep::Fault(CanvasRecordFault::Depth(_))=>{terminal="depth";break;}
                CanvasRecordStep::Fault(CanvasRecordFault::InvalidFraming(_))=>{terminal="invalid";break;}
                CanvasRecordStep::Fault(CanvasRecordFault::Truncated(_))=>{terminal="truncated";break;}
                CanvasRecordStep::Fault(CanvasRecordFault::ChangedSource)=>{terminal="stale";break;}
            }
        }
        assert_eq!((records.as_slice(),terminal),(expected,final_state),"{label}");
        caller.retire(STOCK);
    }
}

#[test]
fn underfunded_and_stale_turns_leave_the_cursor_at_the_original_boundary() {
    let source=format!("{{\"id\":1,\"text\":\"{}\"}}","a".repeat(1500));
    let mut caller=caller();
    let mut cursor=CanvasRecordCursor::new(CanvasRecordLayout::SnapshotPage,5,source.len(),128);
    let funded=RetainedCloneGrant { maximum_copy_bytes:0,..SCAN };
    assert_eq!(step(&mut caller,&mut cursor,source.as_bytes(),5,funded),(CanvasRecordStep::Pending,0));
    assert_eq!(step(&mut caller,&mut cursor,source.as_bytes(),6,SCAN),(CanvasRecordStep::Fault(CanvasRecordFault::ChangedSource),0));
    assert_eq!(step(&mut caller,&mut cursor,source.as_bytes(),5,SCAN),(CanvasRecordStep::Pending,1024));
    let (result,count)=step(&mut caller,&mut cursor,source.as_bytes(),5,SCAN);
    assert_eq!(count,source.len() as u128-1024);
    let CanvasRecordStep::Record(span)=result else { panic!("original complete record"); };
    assert_eq!(span.from_source(5,source.as_bytes()),Some(source.as_bytes()));
    caller.retire(STOCK);
}

#[test]
fn large_snapshot_page_scans_once() {
    const RECORD: &str = r#"{"type":"path","points":[[12,34],[56,78]],"name":"test"}"#;
    let source=RECORD.repeat(10000);
    let mut caller=caller();
    let mut cursor=CanvasRecordCursor::new(CanvasRecordLayout::SnapshotPage,5,source.len(),128);
    for expected in source.as_bytes().chunks_exact(RECORD.len()) {
        let (result,work)=step(&mut caller,&mut cursor,source.as_bytes(),5,SCAN);
        assert_eq!(work,RECORD.len() as u128);
        let CanvasRecordStep::Record(span)=result else { panic!("expected borrowed path record"); };
        let actual=span.from_source(5,source.as_bytes()).unwrap();
        assert_eq!(actual.as_ptr(),expected.as_ptr());
    }
    assert_eq!(step(&mut caller,&mut cursor,source.as_bytes(),5,SCAN),(CanvasRecordStep::Complete,1));
    caller.retire(STOCK);
}
