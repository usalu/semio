//! 🧭️ Detached held transient admission model; not a product protocol.
#[derive(Debug,PartialEq,Eq)]
pub enum Disposition { Apply, DurableCommittedTransientStale, DurableCommittedGenerationExhausted }
/// 🪪️ Decides before applying any held lane; stale does not claim durable rollback.
pub fn admit(captured:u64, live:u64, transient_count:usize) -> Disposition {
    if transient_count == 0 { return Disposition::Apply; }
    if captured != live { return Disposition::DurableCommittedTransientStale; }
    if u64::try_from(transient_count).ok().and_then(|count| live.checked_add(count)).is_none() { return Disposition::DurableCommittedGenerationExhausted; }
    Disposition::Apply
}
/// 🔢️ Replays each transient in the original order at the successive admitted generation.
pub fn replay<T>(initial:u64, items:impl IntoIterator<Item=T>, mut apply:impl FnMut(u64,T)->Result<(),()>) -> Result<u64,()> {
    let mut generation=initial;
    for item in items { apply(generation,item)?;generation=generation.checked_add(1).ok_or(())?; }
    Ok(generation)
}
