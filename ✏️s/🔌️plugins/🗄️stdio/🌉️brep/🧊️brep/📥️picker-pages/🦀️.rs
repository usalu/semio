//! 📥️ Collects an authenticated picked BRep in bounded, paid original-media turns.

fn brep_fragment_size(
    remaining: usize,
    grant: semio_framework_value::RetainedCloneGrant,
    identity: semio_framework_value::RetirementDemand,
    length_bytes: usize,
) -> usize {
    if grant.maximum_items < 2 || grant.maximum_depth < identity.depth {
        return 0;
    }
    let overhead = identity.copy_bytes.saturating_add(length_bytes);
    remaining
        .min(semio_plugin::original_media::natural_source::NATURAL_READ_CHUNK)
        .min(grant.maximum_copy_bytes.saturating_sub(overhead) / 2)
}

/// \u{1f4e5}\uFE0F Collects an authenticated original picker into one bounded Pack input.
pub struct BrepPickerPages {
    reader: Option<semio_plugin::original_media::PickerPagedRead>,
    bytes: std::mem::ManuallyDrop<Option<Vec<u8>>>,
    extent: Option<usize>,
    reserved: bool,
    closing: bool,
    retirement: semio_framework_value::retained_clone::RetainedCloneClose,
}

impl Default for BrepPickerPages {
    fn default() -> Self { Self { reader: None, bytes: std::mem::ManuallyDrop::new(None), extent: None, reserved: false, closing: false, retirement: Default::default() } }
}

impl BrepPickerPages {
    /// \u{1f4cd}\uFE0F Number of original picker bytes placed into the owned Pack input.
    pub fn received(&self) -> usize { self.bytes.as_ref().map_or(0, Vec::len) }
    /// \u23ED\uFE0F Admits the exact picker and moves one funded page fragment per turn under its original Source.
    pub fn step<T, const N: usize>(&mut self, input: &mut semio_plugin::original_media::OriginalGuestMediaInput<T, N>, current: semio_plugin::original_media::OriginalMediaLoan<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
        if self.closing { return Err(ValueError::literal(ValueRefusalKind::Canceled, "BRep source is closing").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if self.extent.is_none() {
            let Some(received) = input.current_input(current, cx)? else { return Ok(false) };
            let len = received.bytes.original().ok_or_else(|| ValueError::invariant("BRep original pages are closing"))?.len();
            if !(super::SOURCE_CARRIER_HEADER_BYTES..=super::INLINE_CARRIER_MAX_BYTES).contains(&len) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "BRep source extent is outside the bounded profile").into()); }
            if !cx.charge_retained_item(std::mem::size_of::<Option<usize>>(), 0, 0)? || !cx.charge_work_unit() { return Ok(false); }
            self.extent = Some(len);
            return Ok(false);
        }
        if self.reader.is_none() {
            semio_plugin::original_media::PickerPagedRead::admit(input, current, &mut self.reader, cx)?;
            return Ok(false);
        }
        let extent = self.extent.ok_or_else(|| ValueError::invariant("BRep source extent is absent"))?;
        if !self.reserved {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<Vec<u8>>>() + std::mem::size_of::<bool>(), capacity_bytes: extent, depth: 1, ..Default::default() };
            let grant = cx.retained_grant();
            let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
                if !effect.funds(demand, 1)? { return Ok(None); }
                if !effect.performed(1)? { return Err(ValueError::invariant("BRep reservation exceeded its Work")); }
                *self.bytes = Some(Vec::new());
                let bytes = self.bytes.as_mut().ok_or_else(|| ValueError::invariant("BRep destination was not retained"))?;
                *effect.actual() = Some(0);
                bytes.try_reserve_exact(extent).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "BRep destination reservation failed").with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))?;
                let actual = bytes.capacity(); *effect.actual() = Some(actual); self.reserved = true;
                let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
                if actual > grant.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "BRep destination exceeded its capacity grant").with_retained_progress(receipt)); }
                Ok(Some(receipt))
            })? else { return Ok(false) };
            cx.consume_work(work);
            match result { Ok(Some(receipt)) => cx.consume_retained(receipt)?, Ok(None) => {}, Err(error) => return Err(semio_framework_job::OriginalTurnFailure::debit_original(error, cx)) }
            return Ok(false);
        }
        let length = self.received();
        let reader = self.reader.as_mut().ok_or_else(|| ValueError::invariant("BRep picker reader is absent"))?;
        if length > extent || reader.position() != length {
            return Err(ValueError::invariant("BRep destination and original picker cursors differ").into());
        }
        if length == extent { return Ok(reader.advance(input, current, &mut [], cx)? == Some(0)); }
        let bytes = self.bytes.as_mut().filter(|bytes| bytes.capacity() >= extent)
            .ok_or_else(|| ValueError::invariant("BRep destination lost its admitted capacity"))?;
        let Some((identity, work)) = reader.demand(input, current, 0, cx)? else { return Ok(false); };
        let length_bytes = std::mem::size_of::<usize>();
        let maximum = brep_fragment_size(extent - length, cx.retained_grant(), identity, length_bytes);
        if maximum == 0 || cx.fuel_remaining() <= work {
            return Ok(false);
        }
        if !cx.charge_retained_item(maximum + length_bytes, 0, 0)? || !cx.charge_work_unit() {
            return Ok(false);
        }
        let mut fragment = [0; semio_plugin::original_media::natural_source::NATURAL_READ_CHUNK];
        match reader.advance(input, current, &mut fragment[..maximum], cx)? {
            None => Ok(false),
            Some(count) if (1..=maximum).contains(&count) => {
                bytes.extend_from_slice(&fragment[..count]);
                Ok(false)
            }
            _ => Err(ValueError::invariant("BRep picker ended before its declared extent").into()),
        }
    }
    /// \u{1f4e4}\uFE0F Transfers only the complete bytes while the same picker loan remains current.
    pub fn take<T, const N: usize>(&mut self, input: &mut semio_plugin::original_media::OriginalGuestMediaInput<T, N>, current: semio_plugin::original_media::OriginalMediaLoan<'_>, output: &mut Option<Vec<u8>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::ValueError;
        if output.is_some() || self.closing || self.extent != Some(self.received()) || !self.reserved { return Err(ValueError::invariant("BRep transfer is not complete").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let reader = self.reader.as_mut().ok_or_else(|| ValueError::invariant("BRep picker reader is absent"))?;
        if reader.advance(input, current, &mut [], cx)? != Some(0) { return Ok(false); }
        if !cx.charge_retained_item(2 * std::mem::size_of::<Option<Vec<u8>>>(), 0, 0)? || !cx.charge_work_unit() { return Ok(false); }
        *output = self.bytes.take();
        Ok(true)
    }
    /// \u{1f6d1}\uFE0F Prevents any later handoff; close retains every unfinished owner.
    pub fn begin_close(&mut self) { self.closing = true; }
    /// \u{1f4d0}\uFE0F Quotes the next reader or byte-buffer close.
    pub fn close_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if self.reader.is_some() { return Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<semio_plugin::original_media::PickerPagedRead>>(), depth: 1, ..Default::default() }); }
        self.retirement.next_owner_demands::<Vec<u8>>(self.bytes.is_some(), &None, body)
    }
    /// \u267B\uFE0F Returns the reader and partial vector through the caller's original close effect.
    pub fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll};
        self.closing = true;
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| {
            if self.reader.is_some() {
                let result = (|| -> Result<RetainedCloneStep, semio_framework_value::ValueError> { if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); } self.reader.take(); Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) })().map_err(Into::into);
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() });
            }
            if self.retirement.is_empty() {
                let turn = self.retirement.begin_granted(&mut self.bytes, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into), work: turn.work })
            } else { self.retirement.step_granted(body, effect) }
        })?;
        Ok(if self.terminal_is_empty() { semio_framework_job::InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    }
    /// \u2705\uFE0F Every owned buffer and reader has been retired or transferred.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.reader.is_none() && self.bytes.is_none() && self.retirement.is_empty() }
}

#[cfg(test)]
mod brep_fragment_tests {
    use super::brep_fragment_size;
    use semio_framework_value::{RetainedCloneGrant, RetirementDemand};

    #[test]
    fn fragments_fit_combined_picker_and_destination_grants() {
        let fixture = serde_json::from_str::<serde_json::Value>(
            include_str!("🧪️brep-fragment-budget.json"),
        ).unwrap();
        assert_eq!(
            semio_plugin::original_media::natural_source::NATURAL_READ_CHUNK,
            fixture["pageLimit"].as_u64().unwrap() as usize,
        );
        for row in fixture["readCases"].as_array().unwrap() {
            let number = |name: &str| row[name].as_u64().unwrap() as usize;
            let grant = RetainedCloneGrant {
                maximum_items: number("availableItems"),
                maximum_copy_bytes: number("availableCopy"),
                maximum_depth: number("availableDepth"),
                ..Default::default()
            };
            let identity = RetirementDemand {
                copy_bytes: number("identityCopy"),
                depth: number("identityDepth"),
                ..Default::default()
            };
            assert_eq!(
                brep_fragment_size(number("remaining"), grant, identity, number("destinationLengthBytes")),
                number("expected"),
                "{}",
                row["id"].as_str().unwrap(),
            );
        }
    }
}
