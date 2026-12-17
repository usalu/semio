//! 🪜️ The turn's executing clock is strided: a quiet loop that asks once per unit must not cost a host clock call per unit.
use semio_plugin_reactor_turn::{guest_turn_executing_us,with_turn_execution_clock};

/// ⚖️ LAW (`🔣️.json`): one turn's executing-time reads answer from a strided clock, so a quiet loop that asks `guest_turn_executing_us` once per unit costs a handful of host clock calls instead of one per unit (inside the browser guest each call is a jco task: about 22% of a 1213 profile of the procedural shard worker), while the readings never run backwards and the settled accumulator is still exact.
#[test]
fn guest_turn_execution_reads_the_host_clock_once_per_stride_not_once_per_call() {
    use std::{cell::Cell,future::{Future,poll_fn},task::{Context,Poll,Waker}};
    thread_local! { static READS:Cell<u64>=const{Cell::new(0)}; static NOW:Cell<u64>=const{Cell::new(0)}; }
    fn clock()->Option<u64>{READS.set(READS.get()+1);NOW.set(NOW.get()+1);Some(NOW.get())}
    let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (calls,maximum_reads)=(law["calls"].as_u64().unwrap(),law["maximumRealReads"].as_u64().unwrap());
    READS.set(0);NOW.set(0);
    let previous=Cell::new(0u64);
    let mut turn=std::pin::pin!(poll_fn(|_|{
        for _ in 0..calls{
            let reading=guest_turn_executing_us().expect("strided executing clock");
            assert!(reading>=previous.get(),"readings never run backwards: {reading} after {}",previous.get());
            previous.set(reading);
        }
        Poll::Ready(())
    }));
    let mut measured=std::pin::pin!(with_turn_execution_clock(turn.as_mut(),clock));
    let mut cx=Context::from_waker(Waker::noop());
    assert!(measured.as_mut().poll(&mut cx).is_ready());
    assert!(READS.get()<=maximum_reads,"{} host clock reads for {calls} calls, at most {maximum_reads} allowed",READS.get());
    let settled=guest_turn_executing_us().expect("a settled turn keeps its accumulator");
    assert_eq!(settled,NOW.get()-1,"the settled accumulator is the exact span between the poll's own first and last real reads");
    assert!(settled>=previous.get());
}
