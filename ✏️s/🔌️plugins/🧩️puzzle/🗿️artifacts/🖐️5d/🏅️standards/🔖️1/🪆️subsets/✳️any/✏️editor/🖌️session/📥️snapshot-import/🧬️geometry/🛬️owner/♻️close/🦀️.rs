//! ♻️ Returns decoder and alias ownership in dependency order before releasing the raw Source.

use super::{GeometryWireOwner, OriginalJsonReceiving, GeometryWire, RetainedOwnedProjection, invalid};
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_value::{OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{OriginalEffectReply, retained_clone_grant_admits};

#[derive(Debug, PartialEq, Eq)]
enum Frontier { Recover, Decoder, DecoderShell, Wire, WireShell, Alias, Done }

fn frontier(receiver: Option<(bool, bool)>, wire: Option<bool>, alias: bool) -> Frontier {
    match (receiver, wire, alias) {
        (Some((true, _)), _, _) => Frontier::Recover,
        (Some((false, false)), _, _) => Frontier::Decoder,
        (Some((false, true)), _, _) => Frontier::DecoderShell,
        (None, Some(false), _) => Frontier::Wire,
        (None, Some(true), _) => Frontier::WireShell,
        (None, None, true) => Frontier::Alias,
        (None, None, false) => Frontier::Done,
    }
}

fn shell<T>() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<Option<T>>(), depth: 1, ..Default::default() }
}

impl GeometryWireOwner {
    /// ♻️ Retires one decoder or alias frontier on the same original media Source.
    pub fn retire_media_decoder(&mut self, cx: &mut StepContext<'_>, source: OriginalSourceBinding, body: usize) -> Result<bool, OriginalTurnFailure> {
        if !self.closing || !source.matches(cx) { return Err(invalid("geometry decoder retirement changed its original media Source").into()); }
        let receiver = self.receiver.as_ref().map(|receiver| (receiver.pending_receiving_demand().is_some(), receiver.terminal_is_empty()));
        let wire = self.wire.as_ref().map(RetainedOwnedProjection::terminal_is_empty);
        let frontier = frontier(receiver, wire, !self.alias.terminal_is_empty());
        match frontier {
            Frontier::Done => return Ok(true),
            Frontier::Recover => { self.recover_receiver(cx)?; return Ok(false); }
            _ => {}
        }

        let mut grant = cx.retained_grant();
        if cx.retirement_should_yield() || grant.maximum_copy_bytes < body { return Ok(false); }
        grant.maximum_copy_bytes = body;
        let demand = match frontier {
            Frontier::Decoder => self.receiver_close_demand(body)?,
            Frontier::DecoderShell => shell::<OriginalJsonReceiving<GeometryWire>>(),
            Frontier::Wire => self.wire.as_ref().ok_or_else(|| invalid("geometry wire retirement lost its owner"))?.close_demand(body)?,
            Frontier::WireShell => shell::<RetainedOwnedProjection<Vec<u8>>>(),
            Frontier::Alias => self.alias.bound_close_demand(self.source.original()?, body)?,
            Frontier::Recover | Frontier::Done => unreachable!(),
        };
        if !retained_clone_grant_admits(grant, demand) {
            if demand.copy_bytes > body { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "geometry decoder retirement exceeds its fixed copy budget").into()); }
            return Ok(false);
        }

        let Some((result, spent)) = cx.with_original_source_effect(grant, |cx, effect| -> Result<OriginalRetirementPoll, ValueError> {
            self.source.authenticate_turn(effect)?;
            match frontier {
                Frontier::Decoder => cx.with_native_retirement(|native| Ok(self.close_receiver_step(native, effect))),
                Frontier::DecoderShell => Ok(as_retirement(self.clear_receiver(effect))),
                Frontier::Wire => Ok(self.wire.as_mut().ok_or_else(|| invalid("geometry wire retirement lost its owner"))?.close_step(body, effect)),
                Frontier::WireShell => Ok(as_retirement(self.clear_wire(effect))),
                Frontier::Alias => self.retire_alias(body, effect),
                Frontier::Recover | Frontier::Done => unreachable!(),
            }
        })? else { return Ok(false); };
        let turn = match result {
            Ok(RetainedWorkPoll::Complete(turn)) => turn,
            Ok(RetainedWorkPoll::Pending { work }) => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
            Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: spent },
        };
        receive_original_retained_work(cx, turn)?;
        Ok(self.receiver.is_none() && self.wire.is_none() && self.alias.terminal_is_empty())
    }

    fn retire_alias(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<OriginalRetirementPoll, ValueError> {
        let start = effect.performed_work();
        let mut answer = None;
        let reply = OriginalEffectReply::borrow(&mut answer)?;
        let source = self.source.original()?;
        drop(self.alias.close_bound_into(source, body, effect, reply)?);
        let work = effect.performed_work().saturating_sub(start);
        Ok(match answer {
            Some(result) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work }),
            None => RetainedWorkPoll::Pending { work },
        })
    }
}

fn as_retirement(turn: RetainedWorkOutcome) -> OriginalRetirementPoll {
    RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(OriginalRetirementFailure::from), work: turn.work })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
