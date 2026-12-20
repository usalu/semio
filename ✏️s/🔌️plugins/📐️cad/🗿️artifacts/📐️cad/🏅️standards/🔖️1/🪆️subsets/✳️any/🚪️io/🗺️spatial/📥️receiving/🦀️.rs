//! 📥️ Funded original JSON capture for a retained spatial file owner.
use super::SpatialModelspaceWire;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_job_native_decode::{OriginalNativeDecodeOutcome, OriginalNativeDecodePolicy};
use semio_framework_pack_json::JsonReadLimits;
use semio_framework_pack_json_output_receiving::{NativeReceivingFailure, OriginalJsonOutputClose, OriginalJsonOutputOutcome, OriginalJsonOutputSource, OriginalReceivingRefusal};
use semio_framework_value::{DslValue, NativeReceive, retained_clone::RetainedCloneStep, retirement::{controlled::ControlledRetirement, RetireOwned}, ValueError, ValueRefusalKind};

/// 🧳️ Binds the containing owner's original file range until the receiver has closed.
pub struct SpatialJsonPreparation<T: NativeReceive<DslValue> + Sync = SpatialModelspaceWire> {
    pointer: usize,
    length: usize,
    source: OriginalJsonOutputSource<T>,
}

impl<T: NativeReceive<DslValue> + Sync> SpatialJsonPreparation<T> {
    /// 🌱️ Declares an allocation-free stage bound to the exact original file range.
    pub fn new(original: &[u8], policy: OriginalNativeDecodePolicy, limits: JsonReadLimits) -> Self {
        Self { pointer: original.as_ptr() as usize, length: original.len(), source: OriginalJsonOutputSource::new(policy, limits) }
    }

    /// ⏯️ Parses or transfers the unique typed wire under the original caller's next funded turn.
    pub fn advance(&mut self, original: &[u8], output: &mut Option<T>, cx: &mut StepContext<'_>) -> Result<Option<OriginalJsonOutputOutcome>, OriginalTurnFailure> {
        if original.as_ptr() as usize != self.pointer || original.len() != self.length {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "spatial JSON changed its original input range").into());
        }
        if output.is_some() {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "spatial JSON capture destination is occupied").into());
        }
        if self.source.ready() { self.source.take_step(output, cx) } else { self.source.receive_step(original, cx) }
    }

    /// 📏️ Quotes the next actual JSON source close action.
    pub fn close_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> { self.source.close_demands(body) }

    /// 📐️ Quotes the exact controlled outcome or captured owner close action.
    pub fn close_owned_demands<U: RetireOwned>(&self, owner: &ControlledRetirement<U>, body: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> { self.source.close_owned_demands(owner, body) }

    /// ♻️ Pays retirement of a captured owner or a prior receive outcome.
    pub fn close_owned_step<U: RetireOwned>(&mut self, owner: &mut ControlledRetirement<U>, cx: &mut StepContext<'_>) -> Result<Option<OriginalNativeDecodeOutcome<RetainedCloneStep>>, OriginalTurnFailure> {
        self.source.close_owned_step(owner, cx)
    }

    /// 🔎️ Borrows the retained typed-receive failure, if any.
    pub fn failure(&self) -> Option<&NativeReceivingFailure> { self.source.failure() }

    /// 🎫️ Borrows the original turn refusal named by a receive outcome.
    pub fn receiving_refusal(&self, ticket: &OriginalReceivingRefusal) -> Option<&OriginalTurnFailure> { self.source.receiving_refusal(ticket) }

    /// 🫳️ Transfers a named original turn refusal to its caller for paid retirement.
    pub fn take_receiving_refusal(&mut self, ticket: OriginalReceivingRefusal) -> OriginalTurnFailure { self.source.take_receiving_refusal(ticket) }

    /// 🧹️ Retires the parser, partial receiver and original source in bounded turns.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<OriginalJsonOutputClose, OriginalTurnFailure> { self.source.close_step(cx) }

    /// ⏳️ Reports whether a native input action must settle before an owned receipt can retire.
    pub fn pending(&self) -> bool { self.source.receiver().is_some_and(|receiver| receiver.pending()) }

    /// ✅️ Reports whether all stage-owned allocations and authorities have closed.
    pub fn terminal_is_empty(&self) -> bool { self.source.terminal_is_empty() }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
