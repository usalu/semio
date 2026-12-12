use semio_framework_dsl_record::BorrowedShape as B;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant};
use super::BorrowedProjectedPackCursor;
use semio_framework_value::{RetainedWorkOutcome,RetainedWorkPoll};
use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};

#[path="../../../../../../🌱️value/📝️text/📦️paged/🧪️tests/native-rig.rs"]
#[allow(dead_code)]
pub(crate) mod staged_rig;

thread_local!{static BANK:std::cell::RefCell<EffectBank>=std::cell::RefCell::new(EffectBank::new(Wallet::new(RetainedCloneGrant{maximum_items:1<<30,maximum_copy_bytes:1<<40,maximum_capacity_bytes:1<<40,maximum_release_bytes:1<<40,maximum_depth:1<<10},1<<50)));}
/// 🪙️ The finite Source stock a normal cursor turn is funded from.
pub(crate) fn stock()->RetainedCloneGrant{BANK.with(|bank|bank.borrow().wallet().remaining())}
/// 🧵️ Runs one cursor turn inside a real original action and returns its result with the heap its operation alone requested and released.
pub(crate) fn turn<T>(grant:RetainedCloneGrant,call:impl FnOnce(&mut RetainedAllocationEffect<'_>)->T)->(T,usize,usize){
 BANK.with(|bank|{
  let mut bank=bank.borrow_mut();let units=bank.wallet().remaining_work();let mut heap=(0,0);
  let poll=bank.run(grant,units,|effect|{let before=effect.performed_work();let(result,requests,releases)=semio_framework_trace_memory_testing::observe_backing(||call(&mut *effect));heap=(requests,releases);RetainedWorkPoll::Complete(RetainedWorkOutcome::<T,()>{result:Ok(result),work:effect.performed_work()-before})}).0;
  assert_ne!(bank.take_admitted(),Some(false));
  match poll{RetainedWorkPoll::Complete(done)=>(done.result.unwrap_or_else(|()|unreachable!("a cursor turn reports no failure of its own")),heap.0,heap.1),RetainedWorkPoll::Pending{..}=>unreachable!("a synchronous cursor turn completes in its own original action")}
 })
}

/// 📨️ The owned wire records its identity projection before publishing the original Source.
pub(crate) fn expected(value:&str) -> Vec<u8> { value.as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect() }
pub(crate) fn grant(capacity:usize,release:usize) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:capacity,maximum_release_bytes:release,maximum_depth:64 } }
pub(crate) fn close(cursor:&mut BorrowedProjectedPackCursor) {
    for _ in 0..20000 {
        let required=cursor.next_close_byte_demand().unwrap();
        if required != 0 {
            let (step,birth,free)=turn(grant(0,required-1),|effect|cursor.close(effect).unwrap());
            assert_eq!((birth,free),(0,0)); assert_eq!(step.progress,Default::default()); assert_eq!(cursor.next_close_byte_demand().unwrap(),required);
        }
        let (step,birth,free)=turn(grant(0,required),|effect|cursor.close(effect).unwrap());
        assert_eq!(birth,0); assert_eq!(free,step.progress.released_bytes); assert!(step.progress.fits(grant(0,required)));
        if step.complete { assert!(cursor.terminal_is_empty()); return; }
    }
    panic!("original Pack symbol owners did not reach bounded terminal close");
}

pub(crate) fn text_shape()->B{B::Text}
