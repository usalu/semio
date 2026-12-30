//! 🔗️ Encodes the attached preview and retires its original byte owners.

use semio_plugin::original_media::with_picker_original_effect;
use semio_plugin::{__job as semio_framework_job, __value as semio_framework_value};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::RetainedCloneClose;
use crate::DerivedGlbEncoding;
use std::mem::{ManuallyDrop, size_of};

type ReturnedBytes = (Vec<u8>, Option<Vec<u8>>);

#[derive(Default)]
pub struct BrepDataUrl {
    encoder: ManuallyDrop<Option<DerivedGlbEncoding>>,
    url: ManuallyDrop<Option<String>>,
    returned: ManuallyDrop<Option<ReturnedBytes>>,
    close: RetainedCloneClose,
}

impl BrepDataUrl {
    pub fn step(&mut self, glb: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.url.is_some() { return Ok(true); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        cx.set_stage("brep-data-url");
        with_picker_original_effect(cx, |effect| {
            let grant = effect.grant();
            if let Some(encoder) = self.encoder.as_mut() {
                if encoder.ready() {
                    let copy_bytes = size_of::<Option<Vec<u8>>>() + size_of::<Option<String>>();
                    let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
                    if !effect.funds(demand, 1)? || !effect.performed(1)? {
                        return Ok(Default::default());
                    }
                    *self.url = Some(encoder.take_encoded().expect("ready BRep data URL retains its backing"));
                    return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() });
                }
                let capacity_bytes = encoder.capacity_demand();
                let demand = RetirementDemand { capacity_bytes, depth: 1, ..Default::default() };
                if !effect.funds(demand, 1)? { return Ok(Default::default()); }
                if capacity_bytes != 0 { *effect.actual() = Some(0); }
                let result = encoder.advance(crate::Base64EncodeGrant {
                    work_units: effect.remaining_work_units()?.min(1024) as usize,
                    copy_bytes: grant.maximum_copy_bytes,
                    capacity_bytes: grant.maximum_capacity_bytes,
                });
                let receipt = encoder.last_receipt();
                if capacity_bytes != 0 { *effect.actual() = Some(receipt.allocated_capacity_bytes); }
                if !effect.performed(receipt.work_units as u64)? {
                    return Err(ValueError::invariant("BRep data URL exceeded its Work"));
                }
                let progress = RetainedCloneProgress {
                    copied_items: usize::from(receipt.work_units > 0 || receipt.allocated_capacity_bytes > 0),
                    copied_bytes: receipt.copied_bytes,
                    retained_capacity_bytes: receipt.allocated_capacity_bytes,
                    ..Default::default()
                };
                return result.map(|_| progress).map_err(|_| {
                    ValueError::literal(ValueRefusalKind::OwnershipLimit, "BRep data URL encoding failed").with_retained_progress(progress)
                });
            }

            if glb.is_none() { return Ok(Default::default()); }
            let copy_bytes = 2 * size_of::<Option<Vec<u8>>>() + size_of::<Option<DerivedGlbEncoding>>();
            let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
            if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(Default::default()); }
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() };
            match DerivedGlbEncoding::new(glb.take().expect("quoted BRep GLB remains present")) {
                Ok(encoder) => {
                    *self.encoder = Some(encoder);
                    Ok(progress)
                }
                Err(bytes) => {
                    *glb = Some(bytes);
                    Err(ValueError::literal(ValueRefusalKind::InvalidValue, "BRep preview is not a bounded GLB").with_retained_progress(progress))
                }
            }
        })?;
        Ok(self.url.is_some())
    }

    pub fn started(&self) -> bool { self.encoder.is_some() }

    pub fn url(&self) -> Option<&str> { self.url.as_deref() }

    pub fn take_url(&mut self) -> Option<String> { self.url.take() }

    pub fn terminal_is_empty(&self) -> bool {
        self.encoder.is_none() && self.url.is_none() && self.returned.is_none() && self.close.is_empty()
    }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.close.is_empty() { return self.close.next_owner_demands::<()>(false, &None, body); }
        if self.returned.is_some() { return self.close.next_owner_demands::<ReturnedBytes>(true, &None, body); }
        if self.encoder.is_some() {
            return Ok(RetirementDemand {
                copy_bytes: size_of::<Option<DerivedGlbEncoding>>() + size_of::<Option<ReturnedBytes>>(),
                depth: 1, ..Default::default()
            });
        }
        self.close.next_owner_demands::<String>(self.url.is_some(), &None, body)
    }

    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        close_original_effect_step(cx, demand, |effect| {
            if !self.close.is_empty() { return self.close.step_granted(body, effect); }
            if self.returned.is_none() && self.encoder.is_some() {
                let result = (|| -> Result<RetainedCloneStep, ValueError> {
                    if !effect.funds(demand, 1)? || !effect.performed(1)? {
                        return Ok(RetainedCloneStep::Progress(Default::default()));
                    }
                    let parts = self.encoder.take().expect("quoted BRep data URL encoder").withdraw();
                    *self.returned = Some((parts.input, parts.output));
                    Ok(RetainedCloneStep::Progress(RetainedCloneProgress {
                        copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
                    }))
                })().map_err(Into::into);
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() });
            }
            let turn = if self.returned.is_some() {
                self.close.begin_granted(&mut self.returned, effect)
            } else {
                self.close.begin_granted(&mut self.url, effect)
            };
            RetainedWorkPoll::Complete(RetainedWorkOutcome {
                result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
                work: turn.work,
            })
        })
    }
}
