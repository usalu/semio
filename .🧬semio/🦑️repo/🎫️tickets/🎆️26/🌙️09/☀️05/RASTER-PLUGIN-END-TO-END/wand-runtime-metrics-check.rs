extern crate self as semio_framework_job;
use std::sync::atomic::{AtomicBool,AtomicU64,Ordering};
static ENABLED:AtomicBool=AtomicBool::new(false);
static CLOCKS:AtomicU64=AtomicU64::new(0);
pub fn runtime_diagnostics_enabled()->bool { ENABLED.load(Ordering::Relaxed) }
fn clock()->Option<u64> { Some(CLOCKS.fetch_add(1,Ordering::Relaxed)) }
#[path="wand-runtime-metrics.rs"] mod metrics;
fn main(){
 let mut disabled=metrics::Metrics::default();
 let start=disabled.start(2,true,clock); disabled.finish(start,clock,Some("completed"),true);
 assert_eq!(CLOCKS.load(Ordering::Relaxed),0);
 ENABLED.store(true,Ordering::Relaxed);
 for outcome in [Some("completed"),Some("cancelled"),Some("failed"),Some("close-failed"),None] {
  let mut m=metrics::Metrics::default();
  let start=m.start(2,true,clock);m.finish(start,clock,outcome,false);
  let start=m.start(13,false,clock);m.finish(start,clock,None,true);
 }
 assert_eq!(CLOCKS.load(Ordering::Relaxed),20);
}
