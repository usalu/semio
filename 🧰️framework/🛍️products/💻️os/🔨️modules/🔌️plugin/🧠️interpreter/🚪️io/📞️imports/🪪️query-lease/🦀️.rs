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
}

impl OriginalQueryHostLease {
    /// 📥️ Admits a trusted actor only after funding its bounded copy and boxed owner.
    pub fn admit(authority: &impl OriginalQueryActorAuthority, cx: &mut StepContext<'_>) -> Result<Option<Box<dyn OriginalHostLease>>, OriginalTurnFailure> {
        cx.original_source_parent()?;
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
        Ok(Some(Box::new(Self { binding: OriginalSourceBinding::borrow(cx), epoch, bytes, len: actor.len() })))
    }
}

impl OriginalHostLease for OriginalQueryHostLease {
    fn source(&self) -> OriginalSourceBinding { self.binding }
    fn epoch(&self) -> u64 { self.epoch }
    fn actor(&self) -> &str { std::str::from_utf8(&self.bytes[..self.len]).expect("original query actor is copied from UTF-8") }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) || cx.original_source_epoch().is_none_or(|epoch| epoch < self.epoch) { return Err(refused("Original query lease retirement changed Source or epoch").into()) }
        if self.len == 0 { return Ok(true) }
        let grant = cx.retained_grant();
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_copy_bytes < size_of::<usize>() || grant.maximum_depth == 0 { return Ok(false) }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<usize>(), ..Default::default() })?;
        cx.consume_fuel(1);
        self.len = 0;
        Ok(true)
    }
    fn terminal_is_empty(&self) -> bool { self.len == 0 }
}

impl Drop for OriginalQueryHostLease {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.len == 0, "original query lease must retire under its Source") }
}

fn refused(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::UnsupportedOwner, message) }
