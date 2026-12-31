//! 🪢️ Retained preflight and commit of one thumbnail map row.

use super::thumbnail_edit::{ThumbnailHandoff, ThumbnailRowQuote, ThumbnailScan, ThumbnailScanStatus, begin_commit_demand, finish_commit_demand};
use super::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Commit {
    #[default]
    Transfer,
    Advance,
    Take,
    StartClose,
    Close,
    Finish,
    Complete,
}

#[derive(Default)]
pub(super) struct ThumbnailRoute {
    scan: ThumbnailScan,
    preflight: Flight,
    commit: Commit,
    commit_flight: Flight,
    quote: Option<ThumbnailRowQuote>,
}

impl ThumbnailRoute {
    pub(super) fn ready(&self) -> bool {
        self.scan.status() == ThumbnailScanStatus::Ready
    }

    pub(super) fn preflight_demand(&self, handoff: &ThumbnailHandoff, diff: Diff<'_>, body: usize, work: u64) -> Result<(RetirementDemand, u64), ValueError> {
        if work == 0 || handoff.row_ready() {
            return Ok((RetirementDemand::default(), 0));
        }
        match self.scan.status() {
            ThumbnailScanStatus::Pending if work >= ThumbnailScan::work_demand() => Ok((ThumbnailScan::demand(), ThumbnailScan::work_demand())),
            ThumbnailScanStatus::Ready => Ok((
                nested(handoff.prepare_demand(diff, body.saturating_sub(1), work)?)?,
                handoff.prepare_work_demand(diff, body.saturating_sub(1), work)?,
            )),
            _ => Ok((RetirementDemand::default(), 0)),
        }
    }

    pub(super) fn preflight_reply<'r>(
        &mut self, handoff: &mut ThumbnailHandoff, diff: Diff<'_>, original: Base<'_>, body: usize,
        maximum: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r, RetainedDiffPreflightAdvance>,
        recover: bool,
    ) -> Result<Done<'r, RetainedDiffPreflightAdvance>, ValueError> {
        let grant = effect.grant();
        let base = effect.performed_work();
        let mut work = 0;
        let result = (|| -> Result<RetainedDiffPreflightAdvance, RetirementPollExit> {
            if !recover {
                if !self.preflight.idle() {
                    return Err(invalid().into());
                }
                if self.scan.status() == ThumbnailScanStatus::Refused {
                    return Ok(RetainedDiffPreflightAdvance::Ready(Default::default(), false));
                }
                if handoff.row_ready() {
                    return Ok(RetainedDiffPreflightAdvance::Ready(Default::default(), true));
                }
                let (demand, required) = self.preflight_demand(handoff, diff, body, maximum)?;
                if required == 0 || !effect.funds(demand, required)? {
                    return Ok(RetainedDiffPreflightAdvance::Progress(Default::default()));
                }
                if self.scan.status() == ThumbnailScanStatus::Pending {
                    let step = native_child(effect, &mut work, |e, r| self.scan.advance(diff.get(), original.get(), e, r))??;
                    return Ok(if self.scan.status() == ThumbnailScanStatus::Refused {
                        RetainedDiffPreflightAdvance::Ready(step.progress(), false)
                    } else {
                        RetainedDiffPreflightAdvance::Progress(step.progress())
                    });
                }
            }
            let child_body = body.saturating_sub(1);
            let step = retained_routed!(
                self.preflight, effect, recover, 1, body, maximum, None, work,
                |r| handoff.prepare(diff, child_body, maximum, &mut effect.nested(child(grant)), r, false),
                handoff.prepare(diff, child_body, maximum, &mut effect.nested(child(grant)), r, true)
            ).map_err(|error| tagged(error, work != 0))?;
            let mut progress = step.progress();
            progress.copied_bytes += 1;
            Ok(if handoff.row_ready() {
                RetainedDiffPreflightAdvance::Ready(progress, true)
            } else {
                RetainedDiffPreflightAdvance::Progress(progress)
            })
        })();
        conclude(effect, base, result, work, RetainedDiffPreflightAdvance::progress, reply)
    }

    const QUOTE_BYTES: usize = 2 * size_of::<Option<ThumbnailRowQuote>>();

    fn reserve(mut demand: RetirementDemand, overhead: usize) -> Result<RetirementDemand, ValueError> {
        demand.copy_bytes = demand.copy_bytes.checked_add(overhead).ok_or_else(invalid)?;
        Ok(demand)
    }

    pub(super) fn commit_demand(&self, handoff: &ThumbnailHandoff, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.ready() || (self.commit == Commit::Transfer && !handoff.row_ready()) {
            return Err(invalid());
        }
        let (demand, work) = match self.commit {
            Commit::Transfer => (begin_commit_demand(), 1),
            Commit::Advance => {
                let quote = handoff.cursor_quote(body)?;
                (Self::reserve(handoff.cursor_demand(body, quote)?, Self::QUOTE_BYTES)?, handoff.cursor_work_demand(body, quote)?)
            }
            Commit::Take => (handoff.cursor_take_demand()?, handoff.cursor_take_work_demand()?),
            Commit::StartClose => (handoff.cursor_begin_close_demand()?, handoff.cursor_begin_close_work_demand()?),
            Commit::Close => (handoff.cursor_close_demand(body)?, handoff.cursor_close_work_demand(body)?),
            Commit::Finish => (finish_commit_demand(), 1),
            Commit::Complete => return Err(invalid()),
        };
        Ok((Self::reserve(demand, size_of::<Commit>())?, work))
    }

    fn commit_failure(error: OriginalRetirementFailure, overhead: usize, work: u128) -> OriginalRetirementFailure {
        if work == 0 {
            return error;
        }
        let mut progress = error.retained_progress();
        progress.copied_bytes = progress.copied_bytes.saturating_add(overhead);
        error.with_retained_progress(progress)
    }

    fn cursor_turn(&self) -> bool {
        matches!(self.commit, Commit::Advance | Commit::Close)
    }

    pub(super) fn requires_birth(&self, handoff: &ThumbnailHandoff) -> bool {
        self.commit_flight.idle() && self.cursor_turn() && handoff.cursor_requires_original_birth()
    }

    pub(super) fn requires_control(&self, handoff: &ThumbnailHandoff) -> bool {
        self.commit_flight.loaned().unwrap_or_else(|| self.cursor_turn() && handoff.cursor_requires_original_control())
    }

    pub(super) fn commit_reply<'r>(
        &mut self, handoff: &mut ThumbnailHandoff, post: &mut RemodelingSnapshot,
        mut original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize, maximum: u64,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool,
    ) -> Result<Done<'r>, ValueError> {
        let grant = effect.grant();
        let base = effect.performed_work();
        let mut work = 0;
        let result = (|| -> Result<RetainedCloneStep, RetirementPollExit> {
            let loaned = self.requires_control(handoff);
            if loaned != original.is_some() {
                return Err(invalid().into());
            }
            if !recover {
                if !self.commit_flight.idle() || self.requires_birth(handoff) {
                    return Err(invalid().into());
                }
                let (demand, required) = self.commit_demand(handoff, body)?;
                if required == 0 || required > maximum || !effect.funds(demand, required)? {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                if self.commit == Commit::Advance {
                    self.quote = Some(handoff.cursor_quote(body)?);
                }
            }
            let quote_bytes = if self.commit == Commit::Advance { Self::QUOTE_BYTES } else { 0 };
            let overhead = size_of::<Commit>() + quote_bytes;
            let reserved = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes.checked_sub(overhead).ok_or_else(invalid)?, ..grant };
            let step = match self.commit {
                Commit::Advance => {
                    let quote = self.quote.ok_or_else(invalid)?;
                    let loan = original.as_deref_mut();
                    retained_routed!(
                        self.commit_flight, effect, recover, 1, body, maximum, loan, work,
                        |r| match original.as_deref_mut() {
                            Some(loan) => handoff.cursor_advance_original(loan, body, quote, &mut effect.nested(reserved), r, false),
                            None => handoff.cursor_advance(body, quote, &mut effect.nested(reserved), r, false),
                        },
                        match original.as_deref_mut() {
                            Some(loan) => handoff.cursor_advance_original(loan, body, quote, &mut effect.nested(reserved), r, true),
                            None => handoff.cursor_advance(body, quote, &mut effect.nested(reserved), r, true),
                        }
                    ).map_err(|error| Self::commit_failure(error, overhead, work))?
                }
                Commit::Close => {
                    let loan = original.as_deref_mut();
                    retained_routed!(
                        self.commit_flight, effect, recover, 2, body, maximum, loan, work,
                        |r| match original.as_deref_mut() {
                            Some(loan) => handoff.cursor_close_original(loan, body, &mut effect.nested(reserved), r, false),
                            None => handoff.cursor_close(body, &mut effect.nested(reserved), r, false),
                        },
                        match original.as_deref_mut() {
                            Some(loan) => handoff.cursor_close_original(loan, body, &mut effect.nested(reserved), r, true),
                            None => handoff.cursor_close(body, &mut effect.nested(reserved), r, true),
                        }
                    ).map_err(|error| Self::commit_failure(error, overhead, work))?
                }
                action if !recover => native_child(effect, &mut work, |effect, r| {
                    let mut child = effect.nested(reserved);
                    match action {
                        Commit::Transfer => handoff.begin(post, &mut child, r),
                        Commit::Take => handoff.cursor_take(&mut child, r),
                        Commit::StartClose => handoff.cursor_begin_close(&mut child, r),
                        Commit::Finish => handoff.finish(post, &mut child, r),
                        _ => Err(invalid()),
                    }
                })??,
                _ => return Err(invalid().into()),
            };
            let mut progress = step.progress();
            progress.copied_bytes += overhead;
            if self.commit == Commit::Advance && handoff.cursor_refused() {
                return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "thumbnail row no longer matches the retained map").with_retained_progress(progress).into());
            }
            let complete = matches!(step, RetainedCloneStep::Complete(_));
            self.commit = match self.commit {
                Commit::Transfer if complete => Commit::Advance,
                Commit::Advance if handoff.cursor_ready() => Commit::Take,
                Commit::Take if complete => Commit::StartClose,
                Commit::StartClose if handoff.cursor_terminal() => Commit::Finish,
                Commit::StartClose if handoff.cursor_begin_close_work_demand()? == 0 => Commit::Close,
                Commit::Close if handoff.cursor_terminal() => Commit::Finish,
                Commit::Finish if complete => Commit::Complete,
                action => action,
            };
            Ok(if self.commit == Commit::Complete { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
        })();
        if self.commit_flight.idle() {
            self.quote = None;
        }
        conclude(effect, base, result, work, |step| step.progress(), reply)
    }
}
