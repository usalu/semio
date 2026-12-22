//! 🎟️ Source-bound custody of an actor issued by a trusted host authority.
use super::OriginalHostLease;
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
use std::mem::size_of;

/// 🔐️ Resolves an actor only after checking the actual Source and authenticated host scope.
pub trait OriginalQueryActorAuthority {
    fn actor<'a>(&'a self, cx: &StepContext<'_>) -> Result<&'a str, OriginalTurnFailure>;
}

/// 🪪️ Retains one bounded trusted actor until the same Source pays its retirement.
pub struct OriginalQueryHostLease {
    binding: OriginalSourceBinding,
    epoch: u64,
    bytes: [u8; 256],
    len: usize,
    released: bool,
}

impl OriginalQueryHostLease {
    /// 📥️ Admits a trusted actor only after funding its bounded copy and boxed owner.
    pub fn admit(authority: &impl OriginalQueryActorAuthority, cx: &mut StepContext<'_>) -> Result<Option<Box<dyn OriginalHostLease>>, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let epoch = cx.original_source_epoch().ok_or_else(|| refused("Original query lease requires a Source epoch"))?;
        if cx.is_cancelled() { return Ok(None) }
        let actor = authority.actor(cx)?;
        if actor.is_empty() || actor.len() > 256 { return Err(refused("Original query actor exceeds its bounded host lease").into()) }
        let copy = size_of::<Self>() + size_of::<Box<dyn OriginalHostLease>>();
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_recipient_is_admitted() || grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_capacity_bytes < size_of::<Self>() || grant.maximum_depth == 0 { return Ok(None) }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: size_of::<Self>(), ..Default::default() })?;
        cx.consume_fuel(1);
        let mut bytes = [0; 256];
        bytes[..actor.len()].copy_from_slice(actor.as_bytes());
        Ok(Some(Box::new(Self { binding: OriginalSourceBinding::borrow(cx), epoch, bytes, len: actor.len(), released: false })))
    }
}

impl OriginalHostLease for OriginalQueryHostLease {
    fn source(&self) -> OriginalSourceBinding { self.binding }
    fn epoch(&self) -> u64 { self.epoch }
    fn actor<'a>(&'a self, cx: &StepContext<'_>) -> Result<&'a str, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.binding.matches(cx) || cx.original_source_epoch().is_none_or(|epoch| epoch < self.epoch) || self.len == 0 { return Err(refused("Original query actor changed Source or epoch").into()) }
        Ok(std::str::from_utf8(&self.bytes[..self.len]).expect("original query actor is copied from UTF-8"))
    }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.binding.matches(cx) || cx.original_source_epoch().is_none_or(|epoch| epoch < self.epoch) { return Err(refused("Original query lease retirement changed Source or epoch").into()) }
        if self.len == 0 {
            if self.released { return Ok(true) }
            let grant = cx.retained_grant();
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_copy_bytes < size_of::<bool>() || grant.maximum_release_bytes < size_of::<Self>() || grant.maximum_depth == 0 { return Ok(false) }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<bool>(), released_bytes: size_of::<Self>(), ..Default::default() })?;
            cx.consume_fuel(1);
            self.released = true;
            return Ok(true)
        }
        let grant = cx.retained_grant();
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_copy_bytes < size_of::<usize>() + self.bytes.len() || grant.maximum_depth == 0 { return Ok(false) }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<usize>() + self.bytes.len(), ..Default::default() })?;
        cx.consume_fuel(1);
        self.bytes.fill(0);
        self.len = 0;
        Ok(false)
    }
    fn terminal_is_empty(&self) -> bool { self.len == 0 && self.released }
}

impl Drop for OriginalQueryHostLease {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "original query lease must retire under its Source") }
}

fn refused(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::UnsupportedOwner, message) }

#[cfg(test)]
mod tests {
 use super::*;
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 use semio_framework_value::RetainedCloneGrant;
 struct Authority(String);
 impl OriginalQueryActorAuthority for Authority {fn actor<'a>(&'a self,_:&StepContext<'_>)->Result<&'a str,OriginalTurnFailure>{Ok(&self.0)}}
 fn clock()->Option<u64>{Some(1000)}
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:100,maximum_copy_bytes:10000,maximum_capacity_bytes:10000,maximum_release_bytes:10000,maximum_depth:16}}
 #[test]
 fn actor_lease_requires_exact_source_and_paid_retirement(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let stock=grant();
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(101),Generation(1),stock,clock,100000,1000000);
  let mut foreign=OriginalJobFixtureCaller::admit(OperationId(102),Generation(1),stock,clock,100000,1000000);
  let mut epoch=1;
  for row in fixture["cases"].as_array().unwrap(){
   let authority=Authority(row["actor"].as_str().unwrap().into());
   let admitted=caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;OriginalQueryHostLease::admit(&authority,cx)});
   if !row["accepted"].as_bool().unwrap(){assert!(admitted.is_err());epoch+=1;continue}
   let mut lease=admitted.unwrap().unwrap();
   assert!(foreign.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;lease.actor(cx).map(str::to_owned)}).is_err());
   epoch+=1;assert_eq!(caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;lease.actor(cx).map(str::to_owned)}).unwrap(),authority.0);
   epoch+=1;assert!(!caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;lease.close_step(cx)}).unwrap());
   let mut denied=stock;denied.maximum_release_bytes=0;epoch+=1;
   assert!(!caller.turn(denied,|cx|{cx.bind_original_source_epoch(epoch)?;lease.close_step(cx)}).unwrap());
   assert!(!lease.terminal_is_empty());
   epoch+=1;assert!(caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;lease.close_step(cx)}).unwrap());
   assert!(lease.terminal_is_empty());drop(lease);epoch+=1;
  }
  caller.retire(stock);foreign.retire(stock);
 }
 #[test]
 fn host_projects_only_the_source_owned_actor_and_retires_it() {
  let stock=grant();let mut caller=OriginalJobFixtureCaller::admit(OperationId(103),Generation(1),stock,clock,100000,1000000);let authority=Authority("actor-ü".into());
  let mut host=caller.turn(stock,|cx|{cx.bind_original_source_epoch(1)?;super::super::OriginalHostState::new(cx)}).unwrap();
  let mut lease=caller.turn(stock,|cx|{cx.bind_original_source_epoch(2)?;OriginalQueryHostLease::admit(&authority,cx)}).unwrap();
  assert!(caller.turn(stock,|cx|{cx.bind_original_source_epoch(3)?;host.admit_query_lease(&mut lease,cx)}).unwrap());
  caller.turn(stock,|cx|{cx.bind_original_source_epoch(4)?;assert_eq!(host.query_actor_index(u32::MAX,cx)?,8);assert_eq!(host.query_actor_index(0,cx)?,97);assert_eq!(host.query_actor_index(99,cx)?,-1);Ok(())}).unwrap();
  for epoch in 5..20 {if caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;host.close_step(cx)}).unwrap(){break}}
  assert!(host.terminal_is_empty());caller.retire(stock);
 }

}
