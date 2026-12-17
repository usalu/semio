use super::*;
use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller,OriginalTurnFailure,RetainedCloneGrant,StepContext,close_original_effect_step};
use semio_framework_value::retirement::controlled::ControlledRetirement;

fn snapshot(revision:u64)->RenderSnapshot{RenderSnapshot::new(revision,CursorRequest::Default,SemioCursor::Default,false,None)}
fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:10_000_000,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:128}}
fn clock()->Option<u64>{Some(1)}
fn caller()->OriginalJobFixtureCaller{OriginalJobFixtureCaller::admit(OperationId(731),Generation(1),stock(),clock,u64::MAX,10_000_000)}
fn turn<T>(caller:&mut OriginalJobFixtureCaller,run:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->T{let grant=caller.within_stock(stock());caller.turn(grant,run).unwrap()}
fn complete_publication(sink:&RenderSnapshotSink,caller:&mut OriginalJobFixtureCaller){
 for _ in 0..1_000_000{if turn(caller,|cx|sink.publish_on_original_caller(cx)){return}std::thread::yield_now();}
 panic!("snapshot publication did not complete");
}
fn publish(sink:&RenderSnapshotSink,caller:&mut OriginalJobFixtureCaller,value:RenderSnapshot){
 let mut incoming=Some(value);
 for _ in 0..1_000_000{if turn(caller,|cx|sink.retain_original_publication(&mut incoming,cx)){break}std::thread::yield_now();}
 assert!(incoming.is_none());complete_publication(sink,caller);
}
fn close(sink:RenderSnapshotSink,mut caller:OriginalJobFixtureCaller){
 for _ in 0..1024{if caller.retirement_turn(caller.within_stock(stock()),|cx|sink.close_on_original_caller(cx)).unwrap(){drop(sink);caller.retire(stock());return}}
 panic!("snapshot sink did not close");
}
fn fixture(revision:u64)->(RenderSnapshotSink,OriginalJobFixtureCaller){let sink=RenderSnapshotSink::new(snapshot(revision));let mut caller=caller();complete_publication(&sink,&mut caller);(sink,caller)}

#[test]
fn acquire_before_any_publish_returns_the_seed(){
 let(sink,caller)=fixture(10);assert_eq!(sink.with_current(|value|value.revision),Some(10));close(sink,caller);
}

#[test]
fn publish_then_acquire_sees_the_new_snapshot(){
 let(sink,mut caller)=fixture(10);publish(&sink,&mut caller,snapshot(11));assert_eq!(sink.with_current(|value|value.revision),Some(11));close(sink,caller);
}

#[test]
fn accepted_cursor_and_theme_publish_as_one_snapshot(){
 let(sink,mut caller)=fixture(10);publish(&sink,&mut caller,RenderSnapshot::new(11,CursorRequest::Default,SemioCursor::EwResize,true,None));assert_eq!(sink.with_current(|value|(value.accepted_cursor,value.accepted_theme_dark)),Some((SemioCursor::EwResize,true)));close(sink,caller);
}

#[test]
fn acquiring_twice_with_no_new_publish_re_presents_the_same_snapshot(){
 let(sink,mut caller)=fixture(10);publish(&sink,&mut caller,snapshot(17));let first=sink.with_current(|value|value.revision);let second=sink.with_current(|value|value.revision);assert_eq!(first,second,"no newer snapshot landed");close(sink,caller);
}

#[test]
fn next_revision_is_monotonic(){
 let(sink,caller)=fixture(10);let a=sink.next_revision();let b=sink.next_revision();assert!(matches!((a,b),(Some(a),Some(b)) if b>a));close(sink,caller);
}

#[test]
fn revision_exhaustion_is_permanent_and_preserves_last_valid_snapshot(){
 let(sink,caller)=fixture(9);sink.next_revision.store(u64::MAX-1,Ordering::Release);assert_eq!(sink.next_revision(),Some(u64::MAX-1));assert_eq!(sink.next_revision(),None);assert_eq!(sink.with_current(|value|value.revision),Some(9));close(sink,caller);
}

#[test]
fn an_acquired_snapshot_survives_being_superseded(){
 let(sink,mut caller)=fixture(10);let held=turn(&mut caller,|cx|sink.acquire_output_on_original_caller(cx)).unwrap();publish(&sink,&mut caller,snapshot(11));publish(&sink,&mut caller,snapshot(12));assert_eq!(held.snapshot().revision,10);assert_eq!(sink.with_current(|value|value.revision),Some(12));
 let mut held=ControlledRetirement::new(held).unwrap_or_else(|_|unreachable!());
 for _ in 0..1024{if held.terminal_is_empty(){break}caller.retirement_turn(caller.within_stock(stock()),|cx|{let body=cx.retained_grant().maximum_copy_bytes;let demand=held.selected_demand(body)?;close_original_effect_step(cx,demand,|effect|held.step(body,effect))?;Ok(())}).unwrap();}
 assert!(held.terminal_is_empty());drop(held);close(sink,caller);
}

#[test]
fn many_publishers_and_readers_never_tear_or_crash(){
 use std::sync::Arc;
 let(sink,seed_caller)=fixture(10);let sink=Arc::new(sink);
 std::thread::scope(|scope|{
  for writer in 0..4u64{let sink=sink.clone();scope.spawn(move||{let mut writer_caller=caller();for i in 0..500u64{publish(&sink,&mut writer_caller,snapshot(1+writer*1000+i));}writer_caller.retire(stock());});}
  for _ in 0..4{let sink=sink.clone();scope.spawn(move||{for _ in 0..500{assert!(sink.with_current(|value|value.revision).is_some());}});}
 });
 let sink=Arc::try_unwrap(sink).ok().unwrap();close(sink,seed_caller);
}

#[test]
fn snapshot_handoff_and_replacement_are_work_until_retired() {
    let (sink, mut caller) = fixture(0);
    assert_eq!(sink.with_current(|value| value.revision), Some(1));
    assert!(sink.original_event_terminal_is_empty());

    let mut incoming = Some(snapshot(0));
    assert!(turn(&mut caller, |cx| sink.retain_original_publication(&mut incoming, cx)));
    assert!(incoming.is_none());
    assert!(!sink.original_event_terminal_is_empty());
    assert!(!turn(&mut caller, |cx| sink.publish_on_original_caller(cx)));
    assert_eq!(sink.with_current(|value| value.revision), Some(1));
    assert!(!sink.original_event_terminal_is_empty());

    complete_publication(&sink, &mut caller);
    assert_eq!(sink.with_current(|value| value.revision), Some(2));
    assert!(sink.original_event_terminal_is_empty());
    close(sink, caller);
}
