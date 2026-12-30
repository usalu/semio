//! 🧳️ Persistent paid source for a natural-file typed JSON receiver.
use super::*;
use semio_framework_pack_json::retained_alias;
use semio_framework_value::retained_clone::RetainedOwnedProjection;

type VecAdmission = RetainedCloneSourceAdmission<Vec<u8>, Vec<u8>>;

/// 📥️ Owns the paged input until a retained contiguous source and alias are ready.
pub struct LayoutReceivingSource {
    input: Option<NaturalFilePagedSource>,
    copy: LayoutPagedCopy,
    bytes: Option<Vec<u8>>,
    admission: Option<VecAdmission>,
    source: Option<RetainedCloneSource<Vec<u8>>>,
    projection: Option<RetainedOwnedProjection<Vec<u8>>>,
    returned: Option<(Vec<u8>, ())>,
    retirement: RetainedCloneClose,
    copied: bool,
    closing: bool,
}

impl LayoutReceivingSource {
    /// 🌱️ Takes the original paged owner into the receiving state.
    pub fn new(input: NaturalFilePagedSource, maximum: usize) -> Self {
        Self { input: Some(input), copy: LayoutPagedCopy::new(maximum), bytes: None, admission: None, source: None, projection: None, returned: None, retirement: RetainedCloneClose::default(), copied: false, closing: false }
    }
    /// 📏️ Reports bytes actually copied by the source effect.
    pub fn copied_bytes(&self) -> usize { self.copy.copied_bytes() }
    /// ⏩️ Advances a single funded copy, Vec-source admission, or retained alias action.
    pub fn step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing { return Err(ValueError::invariant("Layout source is closing").into()); }
        if self.projection.is_some() { return Ok(true); }
        if !self.copied {
            if !self.copy.step(&mut self.input, cx)? { return Ok(false); }
            if !self.copy.take(&mut self.bytes, cx)? { return Ok(false); }
            self.copied = true;
            return Ok(false);
        }
        if self.admission.is_none() && self.source.is_none() {
            if !paid_turn(cx, size_of::<Option<VecAdmission>>() + size_of::<Option<Vec<u8>>>(), false)? { return Ok(false); }
            let bytes = self.bytes.take().ok_or_else(|| ValueError::invariant("Layout copied Vec disappeared"))?;
            self.admission = Some(RetainedCloneSource::admission_owned(bytes, ()));
            return Ok(false);
        }
        if let Some(owner) = self.admission.as_mut() {
            if owner.terminal_is_empty() {
                if paid_turn(cx, size_of::<Option<VecAdmission>>(), false)? { self.admission = None; }
                return Ok(false);
            }
            let grant = cx.retained_grant();
            let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| match owner.phase() {
                "projectionStart" => owner.project_owned(effect),
                "ready" => owner.take_output(&mut self.source, effect),
                _ => owner.advance(effect),
            })? else { return Ok(false) };
            receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work })?;
            return Ok(false);
        }
        let value = self.source.as_ref().ok_or_else(|| ValueError::invariant("Layout Vec source disappeared"))?.try_borrow()?;
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
            let Some((alias, progress)) = retained_alias(value, effect)? else { return Ok(RetainedCloneStep::Progress(Default::default())) };
            self.projection = Some(alias);
            Ok(RetainedCloneStep::Complete(progress))
        })? else { return Ok(false) };
        receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result, work })?;
        Ok(self.projection.is_some())
    }
    /// 🫴️ Gives the JSON admission its retained Vec projection slot.
    pub fn projection_slot(&mut self) -> &mut Option<RetainedOwnedProjection<Vec<u8>>> { &mut self.projection }
    /// ♻️ Requests cancellation or final retirement.
    pub fn begin_close(&mut self) { self.closing = true; }
    /// 🧹️ Retires one owned source frontier under the original scheduler.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.closing { return Err(ValueError::invariant("Layout source close was not begun").into()); }
        let body = cx.retained_grant().maximum_copy_bytes;
        if let Some(projection) = self.projection.as_mut() {
            if !projection.terminal_is_empty() { close_original_effect_step(cx, projection.close_demand(body)?, |effect| projection.close_step(body, effect))?; return Ok(false); }
            if paid_turn(cx, size_of::<Option<RetainedOwnedProjection<Vec<u8>>>>(), true)? { self.projection = None; }
            return Ok(false);
        }
        if let Some(admission) = self.admission.as_mut() {
            if !admission.terminal_is_empty() {
                if admission.phase() == "ready" { close_original_effect_step(cx, admission.take_output_demand(), |effect| RetainedWorkPoll::Complete(admission.take_output(&mut self.source, effect)))?; }
                else { close_original_effect_step(cx, admission.next_return_demand()?, |effect| RetainedWorkPoll::Complete(admission.return_inputs(&mut self.returned, effect)))?; }
                return Ok(false);
            }
            if paid_turn(cx, size_of::<Option<VecAdmission>>(), true)? { self.admission = None; }
            return Ok(false);
        }
        if let Some(source) = self.source.as_mut() {
            if !source.terminal_is_empty() { close_original_effect_step(cx, source.next_close_demand(body)?, |effect| source.close_step(body, effect))?; return Ok(false); }
            if paid_turn(cx, size_of::<Option<RetainedCloneSource<Vec<u8>>>>(), true)? { self.source = None; }
            return Ok(false);
        }
        if self.returned.is_some() || !self.retirement.is_empty() {
            let demand = self.retirement.next_owner_demands::<(Vec<u8>, ())>(self.returned.is_some(), &None, body)?;
            close_original_effect_step(cx, demand, |effect| if self.retirement.is_empty() {
                let turn = self.retirement.begin_granted(&mut self.returned, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            } else { self.retirement.step_granted(body, effect) })?;
            return Ok(false);
        }
        if self.bytes.is_some() {
            let demand = self.retirement.next_owner_demands::<Vec<u8>>(true, &None, body)?;
            close_original_effect_step(cx, demand, |effect| {
                let turn = self.retirement.begin_granted(&mut self.bytes, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(semio_framework_value::OriginalRetirementFailure::from) })
            })?;
            return Ok(false);
        }
        self.copy.begin_close();
        if !self.copy.terminal_is_empty() { self.copy.close_step(cx)?; return Ok(false); }
        if let Some(input) = self.input.as_mut() {
            if !input.terminal_is_empty() { close_original_effect_step(cx, input.next_demand(body)?, |effect| input.step(body, effect))?; return Ok(false); }
            if paid_turn(cx, size_of::<Option<NaturalFilePagedSource>>(), true)? { self.input = None; }
        }
        Ok(self.terminal_is_empty())
    }
    /// 📏️ Quotes the next input frontier under the caller's body allowance.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(projection) = self.projection.as_ref() { return if projection.terminal_is_empty() { Ok(copy_demand::<Option<RetainedOwnedProjection<Vec<u8>>>>()) } else { projection.close_demand(body) }; }
        if let Some(admission) = self.admission.as_ref() { return if admission.terminal_is_empty() { Ok(copy_demand::<Option<VecAdmission>>()) } else if admission.phase() == "ready" { Ok(admission.take_output_demand()) } else { admission.next_return_demand() }; }
        if let Some(source) = self.source.as_ref() { return if source.terminal_is_empty() { Ok(copy_demand::<Option<RetainedCloneSource<Vec<u8>>>>()) } else { source.next_close_demand(body) }; }
        if self.returned.is_some() || !self.retirement.is_empty() { return self.retirement.next_owner_demands::<(Vec<u8>, ())>(self.returned.is_some(), &None, body); }
        if self.bytes.is_some() { return self.retirement.next_owner_demands::<Vec<u8>>(true, &None, body); }
        if !self.copy.terminal_is_empty() { return self.copy.close_demand(body); }
        if let Some(input) = self.input.as_ref() { return if input.terminal_is_empty() { Ok(copy_demand::<Option<NaturalFilePagedSource>>()) } else { input.next_demand(body) }; }
        Ok(Default::default())
    }
    /// ✅️ Every owned input frontier has retired.
    pub fn terminal_is_empty(&self) -> bool {
        self.closing && self.input.is_none() && self.copy.terminal_is_empty() && self.bytes.is_none() && self.admission.is_none() && self.source.is_none() && self.projection.is_none() && self.returned.is_none() && self.retirement.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneGrant;
    fn grant(copy: usize) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: copy, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 128 } }
    #[test]
    fn copied_source_and_vec_admission_close_at_each_cut() { run(1048576); }
    #[test]
    fn paged_input_close_with_smaller_grant() { run(65536); }
    fn run(copy: usize) {
        let expected = vec![37; 72000];
        for cut in [0, 1, 2, 4, 8, 12, 16, 20, 24, 32, usize::MAX] {
            let input = ControlledRetirement::retain(Bytes::try_from_slice(&expected).unwrap());
            let mut owner = LayoutReceivingSource::new(input, 2 * 1024 * 1024);
            let mut caller = OriginalJobFixtureCaller::admit(OperationId(994), Generation(1), grant(1048576), default_now_us, u64::MAX, 1 << 20);
            caller.retain_dispatch().unwrap();
            let mut turns = 0;
            while turns < cut {
                if caller.turn(grant(copy), |cx| owner.step(cx)).unwrap() { break; }
                turns += 1;
                assert!(turns < 512);
            }
            if cut == usize::MAX {
                assert_eq!(owner.copied_bytes(), expected.len());
                assert_eq!(owner.projection_slot().as_ref().unwrap().borrow().unwrap().get().as_slice(), expected.as_slice());
            } else { caller.cancel().cancel_now(); }
            owner.begin_close();
            for _ in 0..512 {
                if owner.terminal_is_empty() { break; }
                caller.turn(grant(copy), |cx| cx.with_original_retirement(|cx| owner.close_step(cx))).unwrap();
            }
            assert!(owner.terminal_is_empty(), "cut {cut}, input={:?}, copy={}, bytes={}, admission={}, source={}, projection={}, returned={}, retirement={}", owner.input.as_ref().map(|x| (x.terminal_is_empty(),x.next_demand(copy))), owner.copy.terminal_is_empty(), owner.bytes.is_some(), owner.admission.is_some(), owner.source.is_some(), owner.projection.is_some(), owner.returned.is_some(), owner.retirement.is_empty());
            caller.retire(grant(copy));
        }
    }
}

#[cfg(test)]
mod source_regression {
    use super::*;
    use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneGrant;
    #[test]
    fn direct_paged_retirement_at_64k_copy_grant() {
        let grant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 128 };
        let input = vec![37; 72000];
        let mut source = ControlledRetirement::retain(Bytes::try_from_slice(&input).unwrap());
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(995), Generation(1), RetainedCloneGrant { maximum_copy_bytes: 1048576, ..grant }, default_now_us, u64::MAX, 1 << 20);
        caller.retain_dispatch().unwrap();
        for _ in 0..512 {
            if source.terminal_is_empty() { break; }
            caller.turn(grant, |cx| cx.with_original_retirement(|cx| {
                let body = cx.retained_grant().maximum_copy_bytes;
                close_original_effect_step(cx, source.next_demand(body)?, |effect| source.step(body, effect))?;
                Ok(())
            })).unwrap();
        }
        assert!(source.terminal_is_empty(), "direct paged source did not retire");
        caller.retire(grant);
    }
}
