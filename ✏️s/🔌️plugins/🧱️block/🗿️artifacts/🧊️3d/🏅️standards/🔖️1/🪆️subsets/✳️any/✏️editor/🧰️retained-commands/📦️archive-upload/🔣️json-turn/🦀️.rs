//! 🔣️ Retained JSON grammar for one verified Block archive member.

use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_pack_json::{
    JsonError, JsonGrammarCursor, JsonMemberPolicy,
    native_decoding::{NativeDecodeContinuation, NativeDecodeControl},
};
use semio_framework_value::{DslValue, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError};
use std::mem::size_of;

const MAXIMUM_WORK: usize = 1024;
const MAXIMUM_BULK_BYTES: usize = 8192;
const MAXIMUM_CAPACITY: usize = 32 * 1024 * 1024;
const OUTPUT_HEADER: usize = size_of::<Option<DslValue>>();

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct ZipJsonRead {
    parser: JsonGrammarCursor<DslValue>,
    continuation: Option<NativeDecodeContinuation>,
    pub(super) output: Option<DslValue>,
}

pub(super) enum JsonTurn { Pending, Progress, Refused }

impl ZipJsonRead {
    pub(super) fn new() -> Self {
        let mut parser = JsonGrammarCursor::new(JsonMemberPolicy::Reject);
        parser.bound_bulk_bytes(MAXIMUM_BULK_BYTES);
        Self { parser, continuation: None, output: None }
    }

    #[cfg(test)]
    pub(super) fn position(&self) -> usize { self.parser.position() }

    pub(super) fn demand(&self, input: &[u8]) -> RetirementDemand {
        if self.output.is_some() {
            return RetirementDemand { copy_bytes: OUTPUT_HEADER, depth: 1, ..Default::default() };
        }
        let mut demand = self.parser.normal_step_demands(input)
            .unwrap_or(RetirementDemand { depth: 1, ..Default::default() });
        demand.copy_bytes = demand.copy_bytes.saturating_add(OUTPUT_HEADER);
        demand
    }

    pub(super) fn step(&mut self, input: &[u8], cx: &mut StepContext<'_>) -> Result<JsonTurn, OriginalTurnFailure> {
        let available = cx.retained_grant();
        let demand = self.demand(input);
        let work = usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(MAXIMUM_WORK).min(available.maximum_items);
        if work == 0 || available.maximum_copy_bytes < demand.copy_bytes
            || available.maximum_capacity_bytes < demand.capacity_bytes
            || available.maximum_release_bytes < demand.release_bytes
            || available.maximum_depth < demand.depth {
            return Ok(JsonTurn::Pending);
        }
        let grant = RetainedCloneGrant {
            maximum_items: work,
            maximum_copy_bytes: available.maximum_copy_bytes.min(MAXIMUM_BULK_BYTES + OUTPUT_HEADER).max(demand.copy_bytes),
            ..available
        };
        let Some(((result, receipt), performed)) = cx.with_original_effect(grant, |cx, effect| {
            let mut active = |_| !cx.is_cancelled();
            let mut control = match self.continuation.take() {
                Some(continuation) => match NativeDecodeControl::resume(continuation, &mut active) {
                    Ok(control) => control,
                    Err((error, continuation)) => return {
                        self.continuation = Some(continuation);
                        (Err(JsonError::from(error)), RetainedCloneProgress::default())
                    },
                },
                None => NativeDecodeControl::new(MAXIMUM_CAPACITY, &mut active),
            };
            let parser_grant = RetainedCloneGrant {
                maximum_copy_bytes: grant.maximum_copy_bytes - OUTPUT_HEADER, ..grant
            };
            let mut result = self.parser.step_source(input, work, &mut control, &mut effect.nested(parser_grant), false);
            let mut receipt = self.parser.normal_step_progress();
            let settled = result.as_mut().ok().and_then(Option::take);
            if let Some(value) = settled {
                self.output = Some(value);
                receipt.copied_bytes += OUTPUT_HEADER;
            }
            if let Err((error, _)) = control.pause().map(|continuation| self.continuation = Some(continuation)) {
                result = Err(error.into());
            }
            (result, receipt)
        })? else { return Ok(JsonTurn::Pending); };
        cx.consume_work(performed);
        if !receipt.fits(grant) {
            return Err(ValueError::invariant("Block archive JSON parse receipt exceeds its grant").with_retained_progress(receipt).into());
        }
        cx.consume_retained(receipt)?;
        Ok(if cx.is_cancelled() { JsonTurn::Pending }
            else if result.is_err() { JsonTurn::Refused }
            else if performed == 0 { JsonTurn::Pending }
            else { JsonTurn::Progress })
    }
}
