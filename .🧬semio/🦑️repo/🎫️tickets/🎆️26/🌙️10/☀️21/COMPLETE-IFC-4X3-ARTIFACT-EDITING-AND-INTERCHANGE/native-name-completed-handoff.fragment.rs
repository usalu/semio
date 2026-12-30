// Ticket-only integration fragment; place in the indicated existing impls after native compilation is available.

// In StagedBodyCursor's own impl, in staged-form/body.rs:
pub fn output_is_complete(&self) -> bool {
    self.phase == 11 && !self.failed && !self.closing
}

// In NameBodyWork's impl, in name-stage-body.rs. None means this fragment does not quote the current phase.
pub(super) fn completed_handoff_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
    if self.phase != 9 || !self.body.output_is_complete() {
        return Ok(None);
    }
    let owner = self.owner.as_ref().ok_or_else(|| invalid("name.body-owner"))?;
    if owner.loan.source().is_none() {
        return Err(invalid("name.body-source"));
    }
    Ok(Some(fixed(size_of::<u8>())))
}

// In NameBodyWork::render, after cancellation, original binding, source loan and context checks,
// before match self.phase. The ready source loan returns true without spending a grant.
if let Some(demand) = self.completed_handoff_demand()? {
    if fits(cx, demand) {
        pay(cx, demand)?;
        self.phase = 10;
    }
    return Ok(None);
}

// A route owning Option<NameBodyWork> delegates closure to the actual retained owner, not a byte estimate.
// When the route's RetainedCloneClose is empty and body.is_some():
// retirement.next_owner_demands::<NameBodyWork>(true, &None, body_limit)
// and retirement.begin_granted(&mut body, effect), then step_granted until empty.
// When a close is already in flight, query next_owner_demands::<NameBodyWork>(false, &None, body_limit).
