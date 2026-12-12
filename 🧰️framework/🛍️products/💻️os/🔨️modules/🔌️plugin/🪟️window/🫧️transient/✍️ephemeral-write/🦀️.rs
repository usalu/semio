//! 🪶️ The single-unit ephemeral write: one typed window transient root replaced in place, with no publication owner, no result page and no journal.
use super::*;
use store::os_store::one_item::LaneItemReceipt;

/// 📏️ The most writes one emit may carry: the bound of the single unit's work, so a pointer transient can never stretch the unit it is published in.
pub const EPHEMERAL_WRITE_MAXIMUM: usize = 8;

/// 🪶️ One typed, latest-wins replacement of a window-owned transient root addressed to an exact window instance.
///
/// 🎯️ Laws: it is applied as ONE unit after every durable lane of its emit drained (ordering), never when the operation is cancelled (cancellation), only the last write per window address survives (latest wins), it queues no result page and is never journaled, checkpointed or undone (no persistence). The write is retained whole until the operation's custody retires it, so it needs no publication owner and no acknowledgement.
#[derive(Debug, semio_framework_value::RetireOwned)]
pub struct EphemeralWrite {
    mutation: WindowTransientMutation,
}

impl EphemeralWrite {
    /// 🏷️ Addresses one typed mutation of the window kind `O` to its exact window instance.
    pub fn of<O: WindowTransientOwner>(window_id: impl Into<String>, mutation: O::Mutation) -> Self {
        Self { mutation: WindowTransientMutation::of::<O>(window_id, mutation) }
    }

    pub fn window_id(&self) -> &str {
        self.mutation.window_id()
    }

    pub fn window_kind_id(&self) -> &str {
        self.mutation.window_kind_id()
    }

    /// 🔁️ Whether `self` and `other` replace the same root of the same window.
    pub fn same_address(&self, other: &Self) -> bool {
        self.window_id() == other.window_id() && self.window_kind_id() == other.window_kind_id()
    }

    /// 🥇️ Whether a later write of `writes` replaces the root `writes[index]` would write.
    pub fn is_superseded(writes: &[Self], index: usize) -> bool {
        writes[index + 1..].iter().any(|later| later.same_address(&writes[index]))
    }

    #[doc(hidden)]
    pub fn erased(&self) -> &dyn ErasedWindowMutationValue {
        self.mutation.mutation.as_ref()
    }
}

impl From<WindowTransientMutation> for EphemeralWrite {
    fn from(mutation: WindowTransientMutation) -> Self {
        Self { mutation }
    }
}

fn write_fault(code: &str, message: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::Framework, FaultCode::new(code), message.into())
}

impl<O: WindowTransientOwner> TypedWindowTransientStoreOwner<O> {
    pub(super) fn write_latest_typed(&mut self, window_id: &str, mutation: &dyn ErasedWindowMutationValue) -> Result<LaneItemReceipt, Fault> {
        let typed = mutation.as_any().downcast_ref::<O::Mutation>().ok_or_else(|| write_fault("window-transient.mutation-type", "ephemeral write did not match its registered window owner"))?;
        let preparation = &self.owners.as_ref().ok_or_else(|| write_fault("window-transient.owner", "ephemeral write lost its live window owner bundle"))?.preparation;
        match preparation.preflight(typed) {
            Ok(footprint) if footprint.is_admissible() => {}
            Ok(_) => return Err(write_fault("window-transient.footprint", "ephemeral write exceeds its fixed one-item footprint")),
            Err(reason) => return Err(write_fault("window-transient.admission", reason)),
        }
        let partition = self.partitions.get_mut(window_id).ok_or_else(|| write_fault("window-transient.partition", "ephemeral write addresses a window without a captured transient partition"))?;
        let live = partition.store.generation_now();
        partition.store.apply_one(live, typed.clone()).map_err(|(reason, _)| write_fault("window-transient.write", reason))
    }
}

impl WindowTransientOwnerRegistry {
    /// ✍️ Replaces the addressed window root in place against its live generation and returns the one receipt; a stale document, a foreign address or an unregistered owner refuses without touching any root.
    #[doc(hidden)]
    pub fn write_latest(&mut self, authority: &WindowTransientAuthority, write: &EphemeralWrite) -> Result<LaneItemReceipt, Fault> {
        if authority.snapshot.document_generation != self.document_generation {
            return Err(write_fault("window-transient.document-generation", "ephemeral write belongs to a replaced document"));
        }
        if write.window_id() != authority.window_id || write.window_kind_id() != authority.window_kind_id {
            return Err(write_fault("window-transient.address", "ephemeral write does not match the operation's exact captured window authority"));
        }
        self.owners
            .get_mut(authority.window_kind_id.as_str())
            .and_then(Option::as_mut)
            .ok_or_else(|| write_fault("window-transient.owner", "ephemeral write has no registered concrete window owner"))?
            .write_latest(write.window_id(), write.erased())
    }
}
