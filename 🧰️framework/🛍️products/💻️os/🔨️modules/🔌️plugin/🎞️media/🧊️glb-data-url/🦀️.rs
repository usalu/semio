//! 🔗️ Encodes the attached preview and retires its original byte owners.

use crate::original_media::with_picker_original_effect;
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::RetainedCloneClose;
use std::mem::{ManuallyDrop, size_of};

type ReturnedBytes = (Vec<u8>, Option<Vec<u8>>);

#[derive(Default)]
pub struct GlbDataUrl {
    encoder: ManuallyDrop<Option<DerivedGlbEncoding>>,
    url: ManuallyDrop<Option<String>>,
    returned: ManuallyDrop<Option<ReturnedBytes>>,
    close: RetainedCloneClose,
}

impl GlbDataUrl {
    pub fn step(&mut self, glb: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.url.is_some() { return Ok(true); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        cx.set_stage("glb-data-url");
        with_picker_original_effect(cx, |effect| {
            let grant = effect.grant();
            if let Some(encoder) = self.encoder.as_mut() {
                if encoder.ready() {
                    let copy_bytes = size_of::<Option<Vec<u8>>>() + size_of::<Option<String>>();
                    let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
                    if !effect.funds(demand, 1)? || !effect.performed(1)? {
                        return Ok(Default::default());
                    }
                    *self.url = Some(encoder.take_encoded().expect("ready GLB data URL retains its backing"));
                    return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() });
                }
                let capacity_bytes = encoder.capacity_demand();
                let demand = RetirementDemand { capacity_bytes, depth: 1, ..Default::default() };
                if !effect.funds(demand, 1)? { return Ok(Default::default()); }
                if capacity_bytes != 0 { *effect.actual() = Some(0); }
                let result = encoder.advance(base64_codec::Base64EncodeGrant {
                    work_units: effect.remaining_work_units()?.min(1024) as usize,
                    copy_bytes: grant.maximum_copy_bytes,
                    capacity_bytes: grant.maximum_capacity_bytes,
                });
                let receipt = encoder.last_receipt();
                if capacity_bytes != 0 { *effect.actual() = Some(receipt.allocated_capacity_bytes); }
                if !effect.performed(receipt.work_units as u64)? {
                    return Err(ValueError::invariant("GLB data URL exceeded its Work"));
                }
                let progress = RetainedCloneProgress {
                    copied_items: usize::from(receipt.work_units > 0 || receipt.allocated_capacity_bytes > 0),
                    copied_bytes: receipt.copied_bytes,
                    retained_capacity_bytes: receipt.allocated_capacity_bytes,
                    ..Default::default()
                };
                return result.map(|_| progress).map_err(|_| {
                    ValueError::literal(ValueRefusalKind::OwnershipLimit, "GLB data URL encoding failed").with_retained_progress(progress)
                });
            }

            if glb.is_none() { return Ok(Default::default()); }
            let copy_bytes = 2 * size_of::<Option<Vec<u8>>>() + size_of::<Option<DerivedGlbEncoding>>();
            let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
            if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(Default::default()); }
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() };
            match DerivedGlbEncoding::new(glb.take().expect("quoted GLB remains present")) {
                Ok(encoder) => {
                    *self.encoder = Some(encoder);
                    Ok(progress)
                }
                Err(bytes) => {
                    *glb = Some(bytes);
                    Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Preview is not a bounded GLB").with_retained_progress(progress))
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
                    let parts = self.encoder.take().expect("quoted GLB data URL encoder").withdraw();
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

/// \u{1f4cf}\uFE0F The first derived BRep preview profile accepts at most this many GLB bytes.
const DERIVED_GLB_MAXIMUM_BYTES: usize = 8192;
/// \u{1f4ce}\uFE0F The same binary glTF data URL prefix used by mesh publication.
const DERIVED_GLB_DATA_URL_PREFIX: &str = "data:model/gltf-binary;base64,";



/// \u{1f9f5}\uFE0F Retained base64 encoding of a completed, bounded derived GLB.
struct DerivedGlbEncoding {
    cursor: base64_codec::Base64EncodeCursor,
}

impl DerivedGlbEncoding {
    /// \u{1f331}\uFE0F Takes the completed GLB bytes without copying; refusal returns the original owner.
    fn new(input: Vec<u8>) -> Result<Self, Vec<u8>> {
        if input.len() < 12 || input.len() > DERIVED_GLB_MAXIMUM_BYTES || &input[..4] != b"glTF"
            || u32::from_le_bytes([input[4], input[5], input[6], input[7]]) != 2
            || u32::from_le_bytes([input[8], input[9], input[10], input[11]]) as usize != input.len() {
            return Err(input);
        }
        match base64_codec::Base64EncodeCursor::new_prefixed(input, DERIVED_GLB_DATA_URL_PREFIX, 1_000_000) {
            Ok(cursor) => Ok(Self { cursor }),
            Err((_, input)) => Err(input),
        }
    }
    /// \u{1f4d0}\uFE0F Bytes of output backing required before the next turn can allocate.
    fn capacity_demand(&self) -> usize { self.cursor.next_capacity_byte_demand() }
    /// \u23ED\uFE0F Encodes only work, copy and capacity admitted by the caller.
    fn advance(&mut self, grant: base64_codec::Base64EncodeGrant) -> Result<base64_codec::Base64EncodeReceipt, base64_codec::Base64ControlError> { self.cursor.advance(grant) }
    /// \u{1f9fe}\uFE0F Observes any allocation and work retained by the last turn, including a failed turn.
    fn last_receipt(&self) -> base64_codec::Base64EncodeReceipt { self.cursor.last_receipt() }
    /// ✅️ Whether the complete data URL can transfer to the representation.
    fn ready(&self) -> bool { self.cursor.complete() }
    /// \u{1f4ca}\uFE0F Number of input bytes already consumed.
    fn consumed(&self) -> usize { self.cursor.consumed() }
    /// \u{1f6d1}\uFE0F Withholds partial output while preserving both owned buffers for retirement.
    fn cancel(&mut self) { self.cursor.cancel(); }
    /// \u{1f4e4}\uFE0F Transfers the complete prefixed data URL bytes once.
    fn take_encoded(&mut self) -> Option<String> { self.cursor.take_text() }
    /// \u267B\uFE0F Returns both remaining buffer owners to the caller for paid retirement.
    fn withdraw(self) -> base64_codec::Base64EncodeParts { self.cursor.withdraw() }
}


#[cfg(test)]
mod tests {
    use super::*;
    use base64_codec::Base64EncodeGrant;
    fn fixture() -> serde_json::Value { serde_json::from_str(include_str!("fixture.json")).unwrap() }
    fn glb() -> Vec<u8> { fixture()["bytes"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect() }
    #[test]
    fn bounded_derived_glb_encoding_withholds_and_returns_owned_input() {
        let mut work = DerivedGlbEncoding::new(glb()).ok().unwrap();
        let capacity = DERIVED_GLB_DATA_URL_PREFIX.len() + 16;
        assert_eq!(work.capacity_demand(), capacity);
        assert_eq!(work.advance(Base64EncodeGrant::default()).unwrap().work_units, 0);
        assert!(work.take_encoded().is_none());
        let prefix_grant = Base64EncodeGrant { work_units: DERIVED_GLB_DATA_URL_PREFIX.len(), copy_bytes: DERIVED_GLB_DATA_URL_PREFIX.len(), capacity_bytes: capacity };
        assert_eq!(work.advance(prefix_grant).unwrap().copied_bytes, DERIVED_GLB_DATA_URL_PREFIX.len());
        while work.consumed() < 12 { work.advance(Base64EncodeGrant { work_units: 1, copy_bytes: 4, capacity_bytes: capacity }).unwrap(); }
        assert_eq!(work.take_encoded().unwrap(), fixture()["url"].as_str().unwrap());
        assert!(work.take_encoded().is_none());
        assert_eq!(work.withdraw().input, glb());
        let mut cancelled = DerivedGlbEncoding::new(glb()).ok().unwrap();
        cancelled.advance(prefix_grant).unwrap();
        cancelled.cancel();
        assert!(cancelled.take_encoded().is_none());
        assert!(cancelled.advance(Base64EncodeGrant { work_units: 1, copy_bytes: 4, capacity_bytes: capacity }).is_err());
        assert_eq!(cancelled.withdraw().input, glb());
        let mut invalid = glb(); invalid[8] = 16;
        assert!(DerivedGlbEncoding::new(invalid).is_err());
    }

}
