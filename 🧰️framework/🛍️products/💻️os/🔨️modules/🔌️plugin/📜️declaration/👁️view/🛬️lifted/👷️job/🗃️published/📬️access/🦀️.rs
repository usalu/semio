//! 🗃️ Bounded fixed-address inference publication and loans.
use super::*;

/// 📬️ Distinguishes a missing or closing owner from a temporarily unavailable loan.
pub enum PublishedAccess<R> { Missing, Busy, Closing, Applied(R) }

impl ArtifactInstanceOperationOwnerHandle {
    /// 📌️ Binds an admitted session to one fixed instance-owned slot under its original caller.
    pub fn publish_inference_slot<T: semio_framework_value::retirement::RetireOwned>(
        &self, slot: usize, name: &'static str, access: &ArtifactInferenceSessionAccess<T>, cx: &mut StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.publish_slot_inner(slot, name, access, false, cx)
    }

    /// 🎟️ Binds only a session whose stored static name is the exact slot capability.
    pub fn publish_exact_inference_slot<T: semio_framework_value::retirement::RetireOwned>(
        &self, slot: usize, name: &'static str, access: &ArtifactInferenceSessionAccess<T>, cx: &mut StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.publish_slot_inner(slot, name, access, true, cx)
    }

    fn publish_slot_inner<T: semio_framework_value::retirement::RetireOwned>(
        &self, slot: usize, name: &'static str, access: &ArtifactInferenceSessionAccess<T>, exact: bool, cx: &mut StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::ValueRefusalKind;
        let invalid = |message| ValueError::literal(ValueRefusalKind::InvariantViolated, message);
        cx.original_source_parent()?;
        if name.len() > 128 || access.phase != 5 || access.source != std::sync::Arc::as_ptr(self.inference()) as usize || access.operation != cx.operation().0 || access.generation != cx.generation().0 || access.name_pointer != name.as_ptr() as usize || access.name_length != name.len() {
            return Err(invalid("published inference source or caller changed").into());
        }
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < name.len() as u64 + 2 { return Ok(false); }
        cx.consume_fuel(1);
        let Ok(mut sessions) = self.inference().try_lock() else { return Ok(false) };
        if sessions.closed || sessions.closing { return Err(invalid("published inference owner is closing").into()); }
        if !sessions.published.accepts(slot, access.index) { return Err(invalid("published inference slot collision or invalid address").into()); }
        let depth = sessions.sessions.next_get_depth_demand(access.index).map_err(ValueError::from)?.max(1);
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || grant.maximum_depth < depth || grant.maximum_copy_bytes < std::mem::size_of::<Option<usize>>() { return Ok(false); }
        cx.consume_fuel(name.len() as u64);
        let Some((known, owner)) = sessions.sessions.get_mut(access.index) else { return Err(invalid("published inference source disappeared").into()) };
        if *known != name || (exact && (known.as_ptr() != name.as_ptr() || known.len() != name.len())) || owner.original_mut().is_none_or(|value| !value.is::<T>()) { return Err(invalid("published inference type or name changed").into()); }
        if sessions.published.get(slot) == Some(access.index) { return Ok(true); }
        if !original_inference_metadata(cx, std::mem::size_of::<Option<usize>>(), depth)? { return Ok(false); }
        assert!(sessions.published.bind(slot, access.index));
        Ok(true)
    }

    /// 🔎️ Borrows one already-published session without allocating or scanning the registry.
    pub fn with_published_inference<T: semio_framework_value::retirement::RetireOwned, R: Copy>(
        &self, slot: usize, name: &'static str, retiring: bool, cx: &mut StepContext<'_>,
        apply: impl FnOnce(&mut T, &mut StepContext<'_>) -> Result<R, semio_framework_job::OriginalTurnFailure>,
    ) -> Result<PublishedAccess<R>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::ValueRefusalKind;
        let invalid = |message| ValueError::literal(ValueRefusalKind::InvariantViolated, message);
        if name.len() > 128 { return Err(invalid("published inference name is too long").into()); }
        if (if retiring { cx.retirement_should_yield() } else { cx.is_cancelled() || cx.should_yield() }) || cx.fuel_remaining() < name.len() as u64 + 1 { return Ok(PublishedAccess::Busy); }
        cx.consume_fuel(1);
        let Ok(mut sessions) = self.inference().try_lock() else { return Ok(PublishedAccess::Busy) };
        if sessions.closed || sessions.closing { return Ok(PublishedAccess::Closing); }
        let Some(index) = sessions.published.get(slot) else { return Ok(PublishedAccess::Missing) };
        let depth = sessions.sessions.next_get_depth_demand(index).map_err(ValueError::from)?.max(1);
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || grant.maximum_depth <= depth { return Ok(PublishedAccess::Busy); }
        cx.consume_fuel(name.len() as u64);
        let Some((known, owner)) = sessions.sessions.get_mut(index) else { return Err(invalid("published inference index disappeared").into()) };
        if *known != name { return Err(invalid("published inference slot has a different name").into()); }
        let value = owner.original_mut().and_then(|value| value.downcast_mut::<T>()).ok_or_else(|| invalid("published inference slot has a different type"))?;
        let loan = RetainedCloneGrant { maximum_depth: grant.maximum_depth - depth, ..grant };
        let call = |cx: &mut StepContext<'_>| cx.with_retained_loan(loan, |cx| apply(value, cx));
        let result = if retiring { cx.with_original_retirement(call)? } else { call(cx)? };
        Ok(PublishedAccess::Applied(result))
    }
    /// 🎟️ Lends one fixed typed slot under its exact static name capability.
    pub fn with_published_slot<T: semio_framework_value::retirement::RetireOwned, R: Copy>(
        &self, slot: usize, name: &'static str, retiring: bool, cx: &mut StepContext<'_>,
        apply: impl FnOnce(&mut T, &mut StepContext<'_>) -> Result<R, semio_framework_job::OriginalTurnFailure>,
    ) -> Result<PublishedAccess<R>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::ValueRefusalKind;
        let invalid = |message| ValueError::literal(ValueRefusalKind::InvariantViolated, message);
        if (if retiring { cx.retirement_should_yield() } else { cx.is_cancelled() || cx.should_yield() }) || cx.fuel_remaining() == 0 { return Ok(PublishedAccess::Busy); }
        let Ok(mut sessions) = self.inference().try_lock() else { cx.consume_fuel(1); return Ok(PublishedAccess::Busy) };
        if sessions.closed || sessions.closing { cx.consume_fuel(1); return Ok(PublishedAccess::Closing); }
        let Some(index) = sessions.published.get(slot) else { cx.consume_fuel(1); return Ok(PublishedAccess::Missing) };
        let depth = sessions.sessions.next_get_depth_demand(index).map_err(ValueError::from)?.max(1);
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || grant.maximum_depth <= depth { cx.consume_fuel(1); return Ok(PublishedAccess::Busy); }
        let Some((known, owner)) = sessions.sessions.get_mut(index) else { cx.consume_fuel(1); return Err(invalid("published inference index disappeared").into()) };
        if known.as_ptr() != name.as_ptr() || known.len() != name.len() { cx.consume_fuel(1); return Err(invalid("published inference static capability changed").into()); }
        let Some(value) = owner.original_mut().and_then(|value| value.downcast_mut::<T>()) else { cx.consume_fuel(1); return Err(invalid("published inference slot has a different type").into()) };
        let loan = RetainedCloneGrant { maximum_depth: grant.maximum_depth - depth, ..grant };
        let before = cx.original_work_units_spent();
        let call = |cx: &mut StepContext<'_>| cx.with_retained_loan(loan, |cx| apply(value, cx));
        let result = if retiring { cx.with_original_retirement(call) } else { call(cx) };
        if cx.original_work_units_spent() == before { cx.consume_fuel(1); }
        Ok(PublishedAccess::Applied(result?))
    }

}
