//! 📜️ Paid retained SPR history decoding on one exact original Source.
use std::sync::Mutex;
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_job_native_decode::{OriginalNativeDecodeIssued, OriginalNativeDecodeSource};
use semio_framework_replication::{OriginalWireSourceIdentity, RetainedWireByteSource};
use semio_framework_value::{OriginalRetirementFailure, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value_native_owned::native_decoding::{OriginalSourceTurnIdentity, OriginalWorkAuthority};
use semio_os_history::{HistoryLog, RetainedHistoryDecode, RetainedHistorySourceStep, RetainedHistoryTurn};
use semio_plugin_document_media::{ArchiveWorkProducer, ArchiveWorkTurn, document_archive_history_decoder};

struct StepTurn<'a, 'b> { actual: Mutex<&'a mut StepContext<'b>>, closing: bool }
impl RetainedHistoryTurn for StepTurn<'_, '_> {
    fn should_yield(&self) -> bool { self.actual.try_lock().map_or(true, |cx| if self.closing { cx.retirement_should_yield() } else { cx.should_yield() }) }
    fn is_cancelled(&self) -> bool { self.actual.try_lock().map_or(true, |cx| cx.is_cancelled()) }
}
impl ArchiveWorkTurn for StepTurn<'_, '_> {
    fn work_turn(&self) -> Option<OriginalSourceTurnIdentity> { self.actual.try_lock().ok().and_then(|cx| cx.original_source_turn_identity()) }
    fn admits(&self, observed: u64, additional: u64) -> Result<bool, ValueError> {
        let cx = self.actual.try_lock().map_err(|_| ValueError::invariant("history decode caller is already borrowed"))?;
        let paused = if self.closing { cx.retirement_should_yield() } else { cx.should_yield() };
        Ok(!paused && (self.closing || !cx.is_cancelled()) && observed.checked_add(additional).is_some_and(|work| work <= cx.fuel_remaining()))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct SourceBinding { original: OriginalSourceBinding, source: usize, bytes: OriginalWireSourceIdentity }
impl SourceBinding {
    fn read(source: &dyn RetainedWireByteSource, cx: &StepContext<'_>) -> Result<Self, ValueError> {
        let parent = cx.original_source_parent()?;
        parent.validate_borrowed_context(cx)?;
        Ok(Self { original: OriginalSourceBinding::borrow(cx), source: parent.source_identity()?, bytes: source.original_source_identity() })
    }
}

/// 🚧️ Both the producer refusal and an independent receiving refusal remain owned by the caller.
pub enum HistoryDecodeFailure {
    Value(ValueError),
    Producer { failure: OriginalRetirementFailure, receiving: Option<OriginalTurnFailure> },
    Receiving(OriginalTurnFailure),
}
impl From<ValueError> for HistoryDecodeFailure { fn from(value: ValueError) -> Self { Self::Value(value) } }

/// 🧵️ A decoder whose input, funding Source and outstanding native work stay bound across turns.
pub struct PaidHistoryDecode {
    binding: SourceBinding,
    decoder: Option<RetainedHistoryDecode>,
    work: OriginalWorkAuthority<ArchiveWorkProducer>,
}
impl PaidHistoryDecode {
    /// 📥️ Creates a decoder for this immutable byte owner and the current original Source.
    pub fn new(source: &dyn RetainedWireByteSource, cx: &StepContext<'_>) -> Result<Self, ValueError> {
        let binding = SourceBinding::read(source, cx)?;
        Ok(Self { binding, decoder: Some(document_archive_history_decoder(binding.bytes.extent)?), work: OriginalWorkAuthority::new(ArchiveWorkProducer) })
    }
    fn validate(&self, source: &dyn RetainedWireByteSource, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if self.binding != SourceBinding::read(source, cx)? { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "history decode requires its original Source and immutable byte owner")); }
        Ok(())
    }
    /// 📏️ Quotes the next decoder or cancellation retirement turn.
    pub fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.decoder.as_ref().map_or(Ok(Default::default()), |decoder| if decoder.terminal_is_empty() { Ok(RetirementDemand { copy_bytes: std::mem::size_of::<RetainedHistoryDecode>(), depth: 1, ..Default::default() }) } else { decoder.demands(body) })
    }
    /// 📤️ Advances into a caller-owned empty slot; any produced log remains there even on receipt refusal.
    pub fn advance(&mut self, source: &dyn RetainedWireByteSource, cx: &mut StepContext<'_>, output: &mut Option<HistoryLog>) -> Result<RetainedHistorySourceStep, HistoryDecodeFailure> {
        self.validate(source, cx)?;
        if output.is_some() { return Err(ValueError::invariant("history recipient must be empty before a decode turn").into()); }
        let decoder = self.decoder.as_mut().ok_or_else(|| ValueError::invariant("history decoder already closed"))?;
        let grant = cx.retained_grant();
        let fuel = cx.fuel_remaining();
        let actual = StepTurn { actual: Mutex::new(&mut *cx), closing: false };
        let turn = match self.work.with_loan(&mut (&actual as &dyn ArchiveWorkTurn), |loan| decoder.step(source, &actual, grant, output, loan)) {
            Ok(turn) => turn,
            Err(error) => RetainedWorkOutcome { work: 0, result: Err(OriginalRetirementFailure::from_work_refusal(error)) },
        };
        drop(actual);
        let progress = decoder.take_receipt().map_or_else(|| match &turn.result { Err(error) => error.retained_progress(), _ => RetainedCloneProgress::default() }, |(_, progress)| progress);
        let observed = u64::try_from(decoder.last_turn_native_work()).unwrap_or(u64::MAX);
        let step = receive(cx, grant, fuel, turn, progress, observed)?;
        if matches!(step, RetainedHistorySourceStep::Ready) && (output.is_none() || !decoder.terminal_is_empty()) {
            return Err(ValueError::invariant("ready history did not transfer its terminal log").into());
        }
        Ok(step)
    }
    /// 🧹️ Retires the decoder under the same Source, even after cancellation or refusal.
    pub fn close_step(&mut self, source: &dyn RetainedWireByteSource, cx: &mut StepContext<'_>) -> Result<RetainedCloneStep, HistoryDecodeFailure> {
        self.validate(source, cx)?;
        let Some(decoder) = self.decoder.as_mut() else { return Ok(RetainedCloneStep::Complete(Default::default())) };
        if decoder.terminal_is_empty() {
            if self.work.has_live_actions() { return Err(ValueError::invariant("terminal history decoder retains native work").into()); }
            let grant = cx.retained_grant();
            let bytes = std::mem::size_of::<RetainedHistoryDecode>();
            if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.decoder.take();
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
            cx.consume_retained(progress)?; cx.consume_fuel(1);
            return Ok(RetainedCloneStep::Complete(progress));
        }
        let grant = cx.retained_grant();
        let fuel = cx.fuel_remaining();
        let actual = StepTurn { actual: Mutex::new(&mut *cx), closing: true };
        let turn = match self.work.with_loan(&mut (&actual as &dyn ArchiveWorkTurn), |loan| decoder.close_step(source, &actual, grant, loan)) {
            Ok(turn) => turn,
            Err(error) => RetainedWorkOutcome { work: 0, result: Err(OriginalRetirementFailure::from_work_refusal(error)) },
        };
        drop(actual);
        let progress = decoder.take_receipt().map_or_else(|| match &turn.result { Err(error) => error.retained_progress(), _ => RetainedCloneProgress::default() }, |(_, progress)| progress);
        let observed = u64::try_from(decoder.last_turn_native_work()).unwrap_or(u64::MAX);
        receive(cx, grant, fuel, turn, progress, observed)
    }
    /// 🫙 The adapter can be released only after the actual decoder and its work are terminal.
    pub fn terminal_is_empty(&self) -> bool { self.decoder.is_none() && !self.work.has_live_actions() }
}
impl Drop for PaidHistoryDecode { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "history decoder requires paid terminal retirement"); } }

fn receive<T>(cx: &mut StepContext<'_>, grant: semio_framework_value::RetainedCloneGrant, fuel: u64, turn: RetainedWorkOutcome<T, OriginalRetirementFailure>, progress: RetainedCloneProgress, observed: u64) -> Result<T, HistoryDecodeFailure> {
    let received = OriginalNativeDecodeSource::receive_observed_work(cx, grant, fuel, OriginalNativeDecodeIssued { value: turn.result, grant, progress, work: u64::try_from(turn.work).unwrap_or(u64::MAX) }, observed);
    match (received.value, received.receiving_refusal) {
        (Ok(value), None) => Ok(value),
        (Ok(_), Some(refusal)) => Err(HistoryDecodeFailure::Receiving(refusal)),
        (Err(failure), receiving) => Err(HistoryDecodeFailure::Producer { failure, receiving }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_binding_matches_neutral_vectors() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        let binding = |row: &serde_json::Value| (row["operation"].as_u64().unwrap(), row["generation"].as_u64().unwrap(), row["source"].as_u64().unwrap(), OriginalWireSourceIdentity { address: row["address"].as_u64().unwrap() as usize, extent: row["extent"].as_u64().unwrap() as usize, range_start: row["rangeStart"].as_u64().unwrap_or(0) as usize, authority: row["authority"].as_array().map(|value| (value[0].as_u64().unwrap(), value[1].as_u64().unwrap())) });
        let expected = binding(&fixture["cases"][0]);
        for row in fixture["cases"].as_array().unwrap() { assert_eq!(binding(row) == expected, row["accepted"].as_bool().unwrap(), "{}", row["id"]); }
    }
    #[test]
    fn cancelled_partial_decode_retires_on_the_original_caller() {
        use semio_framework_job::{OriginalJobFixtureCaller, Generation, allocate_operation_id};
        use semio_framework_value::RetainedCloneGrant;
        let grant = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 134217728, maximum_capacity_bytes: 268435456, maximum_release_bytes: 536870912, maximum_depth: 4096 };
        let bytes = vec![0u8; 128];
        let operation = allocate_operation_id();
        let mut caller = OriginalJobFixtureCaller::admit(operation, Generation(1), grant, || Some(1000), 1500, 1000000);
        let mut decoder = None;
        caller.turn(grant, |cx| { decoder = Some(PaidHistoryDecode::new(&bytes, cx)?); Ok(()) }).unwrap();
        let mut output = None;
        let mut foreign = OriginalJobFixtureCaller::admit(operation, Generation(1), grant, || Some(1000), 1500, 1000000);
        let refused = foreign.turn(grant, |cx| Ok(decoder.as_mut().unwrap().advance(&bytes, cx, &mut output).is_err())).unwrap();
        assert!(refused && output.is_none());
        foreign.fund_closure(65536, 0); foreign.retire(grant);
        let mut result = None;
        caller.turn(grant, |cx| { result = Some(decoder.as_mut().unwrap().advance(&bytes, cx, &mut output)); Ok(()) }).unwrap();
        assert!(matches!(result, Some(Ok(_))));
        assert!(output.is_none());
        caller.cancel().cancel_now();
        for _ in 0..4096 {
            if decoder.as_ref().unwrap().terminal_is_empty() { break; }
            caller.turn(grant, |cx| { result = None; let closed = decoder.as_mut().unwrap().close_step(&bytes, cx); assert!(closed.is_ok()); Ok(()) }).unwrap();
        }
        assert!(decoder.as_ref().unwrap().terminal_is_empty());
        drop(decoder); caller.fund_closure(65536, 0); caller.retire(grant);
    }

}
