//! 🧾️ Receives the typed glTF owner from immutable original JSON and pays retirement for both owners.
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_job_native_decode::OriginalNativeDecodePolicy;
use semio_framework_pack_json::JsonReadLimits;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::{io::GltfAssetVersionCheck, schema::snapshot::GltfDocument};
use semio_framework_pack_json_output_receiving::{
    OriginalJsonOutputClose, OriginalJsonOutputFailure, OriginalJsonOutputSource,
};
use semio_framework_value::{
    DslValue, NativeReceive, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind,
    retirement::controlled::ControlledRetirement,
};

#[derive(Clone,Copy)]
struct WireIdentity { source: OriginalSourceBinding, address: usize, length: usize }

/// 🪪️ A live borrow proving this receiver returned its exact original JSON source.
pub(super) struct WireReleaseProof<'a> { identity: WireIdentity, lifetime: std::marker::PhantomData<&'a ()> }
impl WireReleaseProof<'_> {
    pub(super) fn matches(&self, input: &[u8], cx: &StepContext<'_>) -> bool {
        self.identity.source.matches(cx) && self.identity.address == input.as_ptr() as usize && self.identity.length == input.len()
    }
}

/// 📥️ Owns the typed output and receiver under the same caller that supplies the wire.
pub(super) struct WireReceive<T: NativeReceive<DslValue> + Sync> {
    source: OriginalJsonOutputSource<T>,
    output: ControlledRetirement<T>,
    closing: bool,
    settled: bool,
    input: Option<WireIdentity>,
    version_check: GltfAssetVersionCheck,
}

impl<T: NativeReceive<DslValue> + Sync> WireReceive<T> {
    pub(super) fn new(limits: JsonReadLimits) -> Self {
        let policy = OriginalNativeDecodePolicy { maximum_owned_bytes: limits.maximum_allocation_bytes };
        Self {
            source: OriginalJsonOutputSource::new(policy, limits),
            output: ControlledRetirement::empty(),
            closing: false,
            settled: false,
            input: None,
            version_check: GltfAssetVersionCheck::default(),
        }
    }

    /// 📖️ Advances one original JSON turn while the caller keeps the wire owner's address and extent stable.
    pub(super) fn advance(&mut self, input: &[u8], cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing {
            return Err(ValueError::invariant("glTF JSON receiving is closing").into());
        }
        if self.settled { return Ok(true); }
        if self.output.original().is_some() { return Err(ValueError::invariant("unconfirmed glTF JSON output must retire").into()); }
        if let Some(identity) = self.input {
            if !identity.source.matches(cx) || identity.address != input.as_ptr() as usize || identity.length != input.len() { return Err(ValueError::invariant("glTF JSON input changed").into()); }
        } else {
            let grant = cx.retained_grant(); let copy = std::mem::size_of::<WireIdentity>();
            if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 { return Ok(false); }
            cx.original_source_parent()?; cx.consume_fuel(1); cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?;
            self.input = Some(WireIdentity { source: OriginalSourceBinding::borrow(cx), address: input.as_ptr() as usize, length: input.len() });
        }
        let taking = self.source.ready();
        let outcome = if taking {
            let slot = self.output.original_slot_mut()
                .ok_or_else(|| ValueError::invariant("glTF JSON output slot is closing"))?;
            self.source.take_step(slot, cx)?
        } else {
            self.source.receive_step(input, cx)?
        };
        if let Some(outcome) = outcome {
            if let Some(ticket) = outcome.receiving_refusal {
                return Err(self.source.take_receiving_refusal(ticket));
            }
            match outcome.value {
                Ok(RetainedCloneStep::Complete(_)) if taking && self.output.original().is_some() => self.settled = true,
                Ok(_) => {}
                Err(OriginalJsonOutputFailure::Refused(error)) => return Err(error.into()),
                Err(OriginalJsonOutputFailure::Stored(progress)) => {
                    return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "the glTF JSON document could not be decoded")
                        .with_retained_progress(progress).into());
                }
            }
        }
        Ok(self.settled)
    }

    /// 🔎️ Borrows the settled output without releasing the receiver or source.
    pub(super) fn output(&self) -> Option<&T> {
        if self.closing || !self.settled { None } else { self.output.original() }
    }

    /// 📏️ Quotes retirement of the original JSON receiver while retaining the confirmed document.
    pub(super) fn wire_close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.closing || !self.settled { return Err(ValueError::invariant("glTF document is not available for wire release")); }
        if self.source.terminal_is_empty() { Ok(Default::default()) } else { self.source.close_demands(body) }
    }

    /// 📭️ Reports that the decoder no longer retains the original JSON wire.
    pub(super) fn wire_released(&self) -> bool { self.settled && self.source.terminal_is_empty() }

    /// 🤝️ Lends the confirmed typed slot after its original wire is released.
    pub(super) fn released_slot(&mut self, cx: &StepContext<'_>) -> Option<&mut Option<T>> {
        if self.closing || !self.wire_released() || self.input.is_none_or(|input| !input.source.matches(cx)) {
            return None;
        }
        self.output.original_slot_mut()
    }

    /// 🪪️ Borrows proof that the exact original JSON source has been released.
    pub(super) fn release_proof(&self) -> Option<WireReleaseProof<'_>> {
        if self.closing || !self.wire_released() { return None; }
        Some(WireReleaseProof { identity: self.input?, lifetime: std::marker::PhantomData })
    }

    fn close_source(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.source.terminal_is_empty() { return Ok(true); }
        if let OriginalJsonOutputClose::Producer(Some(outcome)) = self.source.close_step(cx)? {
            if let Some(ticket) = outcome.receiving_refusal { return Err(self.source.take_receiving_refusal(ticket)); }
            outcome.value?;
        }
        Ok(self.source.terminal_is_empty())
    }

    /// 📏️ Quotes the next close on the original receiver or the unpublished typed owner.
    pub(super) fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.source.terminal_is_empty() {
            self.output.selected_demand(body)
        } else {
            self.source.close_demands(body)
        }
    }

    /// ♻️ Returns decoder custody before retiring an unpublished typed output.
    pub(super) fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.closing = true;
        if self.source.terminal_is_empty() {
            return super::retirement::step(&mut self.output, cx);
        }
        self.close_source(cx)?;
        Ok(false)
    }

    pub(super) fn terminal_is_empty(&self) -> bool {
        self.source.terminal_is_empty() && self.output.terminal_is_empty()
    }
}

impl WireReceive<GltfDocument> {
    /// ♻️ Checks the typed asset header in funded pages before returning decoder custody.
    pub(super) fn finish_wire(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || !self.settled || self.input.is_none_or(|input| !input.source.matches(cx)) {
            return Err(ValueError::invariant("glTF document is not available for wire release").into());
        }
        if cx.is_cancelled() {
            self.closing = true;
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "glTF import was cancelled").into());
        }
        if !self.version_check.finished() {
            let demand = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<GltfAssetVersionCheck>(), ..Default::default() };
            let budget = cx.fuel_remaining().min(128);
            if cx.should_yield() || budget == 0 || cx.retained_grant().maximum_depth == 0 || !demand.fits(cx.retained_grant()) {
                return Ok(false);
            }
            let document = self.output().ok_or_else(|| ValueError::invariant("glTF version check lost its document"))?;
            let mut version = self.version_check;
            let mut work = 0;
            let mut result = Ok(false);
            while work < budget && result == Ok(false) {
                result = version.advance(&document.asset);
                work += 1;
            }
            cx.consume_fuel(work);
            result.map_err(|message| ValueError::literal(ValueRefusalKind::InvalidValue, message))?;
            cx.consume_retained(demand)?;
            self.version_check = version;
            return Ok(false);
        }
        self.close_source(cx)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
