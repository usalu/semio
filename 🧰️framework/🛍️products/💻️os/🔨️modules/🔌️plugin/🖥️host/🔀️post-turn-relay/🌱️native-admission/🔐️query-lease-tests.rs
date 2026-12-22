//! 🧪️ Query lease admission and early close remain on their actual Source.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, OriginalSourceBinding};
use semio_framework_value::RetainedCloneGrant;

struct Lease { source: OriginalSourceBinding, epoch: u64, closed: bool }
impl OriginalHostLease for Lease {
    fn source(&self) -> OriginalSourceBinding { self.source }
    fn epoch(&self) -> u64 { self.epoch }
    fn actor<'a>(&'a self, cx: &StepContext<'_>) -> Result<&'a str, OriginalTurnFailure> { if !self.source.matches(cx) { return Err(refused("test Source changed").into()); } Ok("actor") }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { if !self.source.matches(cx) { return Err(refused("test Source changed").into()); } let g=cx.retained_grant();let bytes=std::mem::size_of::<Lease>();if cx.retirement_should_yield() || cx.fuel_remaining()==0 || g.maximum_items==0 || g.maximum_copy_bytes<1 || g.maximum_release_bytes<bytes || g.maximum_depth==0 { return Ok(false); }cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:1,released_bytes:bytes,..Default::default()})?;cx.consume_fuel(1); self.closed=true; Ok(true) }
    fn terminal_is_empty(&self) -> bool { self.closed }
}
impl Drop for Lease { fn drop(&mut self) { assert!(std::thread::panicking() || self.closed); } }
fn clock() -> Option<u64> { Some(1000) }
fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 16 } }
#[test]
fn query_lease_uses_actual_source_and_closes_before_drop() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("🔐️query-lease.json")).unwrap(); let grant=stock();
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(101),Generation(1),grant,clock,100000,1000000); let mut foreign=OriginalJobFixtureCaller::admit(OperationId(102),Generation(1),grant,clock,100000,1000000);
    let mut slot=QueryLeaseSlot::default(); let mut calls=0usize;
    for row in fixture["cases"].as_array().unwrap() { let mut offered=grant; offered.maximum_copy_bytes=row["copy"].as_u64().unwrap() as usize;
        let acquired=caller.refreshed_turn(offered,|cx|{cx.bind_original_source_epoch(1)?;slot.acquire(&mut |cx|{calls+=1;let bytes=std::mem::size_of::<Lease>();cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);let lease=Lease{source:OriginalSourceBinding::borrow(cx),epoch:1,closed:false};Ok(Some(Box::new(lease)))},cx)}).unwrap();
        assert_eq!(acquired,row["acquired"].as_bool().unwrap()); assert_eq!(calls,row["calls"].as_u64().unwrap() as usize);
    }
    assert!(foreign.retirement_turn(grant,|cx|{cx.bind_original_source_epoch(1)?;slot.close_step(cx)}).is_err());
    while !slot.is_empty() { caller.retirement_turn(grant,|cx|{cx.bind_original_source_epoch(2)?;slot.close_step(cx)}).unwrap(); }
    caller.retire(grant); foreign.retire(grant);
}
