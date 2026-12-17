//! 📚 Sequences framing and strict decoding over one immutable original Canvas source.
use std::mem::size_of;
use semio_framework_job::RetainedCloneProgress;
use semio_framework_pack_json::{JsonError, JsonGrammarCursor};
use semio_framework_value::{DslValue, OriginalRetirementPoll, RetainedAllocationEffect, ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use crate::canvas_record_cursor::{CanvasRecordCursor, CanvasRecordFault, CanvasRecordLayout, CanvasRecordSpan, CanvasRecordStep};
use crate::canvas_record_grammar::{CanvasBorrowedRecordGrammar, CanvasRecordGrammarStep};

const PARSE_UNITS_PER_TURN: usize = 64;
const RETIRE_BODY_BYTES: usize = 1024;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CanvasRecordSequenceFault { Framing(CanvasRecordFault), Grammar }
pub enum CanvasRecordSequenceStep { Pending, PrivateRecord(ControlledRetirement<DslValue>), Complete, Fault(CanvasRecordSequenceFault), Closed }
pub enum CanvasRecordSequencePoll { Advance(CanvasRecordSequenceStep, RetainedCloneProgress), Retire(OriginalRetirementPoll) }

enum Cleanup {
    Record(ControlledRetirement<DslValue>),
    Error(ControlledRetirement<JsonError>),
    Parser(ControlledRetirement<JsonGrammarCursor<DslValue>>),
}

impl Cleanup {
    fn terminal_is_empty(&self) -> bool {
        match self {
            Self::Record(owner) => owner.terminal_is_empty(),
            Self::Error(owner) => owner.terminal_is_empty(),
            Self::Parser(owner) => owner.terminal_is_empty(),
        }
    }

    fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let copy = effect.grant().maximum_copy_bytes.min(RETIRE_BODY_BYTES);
        match self {
            Self::Record(owner) => owner.step(copy, effect),
            Self::Error(owner) => owner.step(copy, effect),
            Self::Parser(owner) => owner.step(copy, effect),
        }
    }
}

#[derive(Clone, Copy)]
enum Phase { Scan, Parse, Offer, RetireParser, Complete, Fault(CanvasRecordSequenceFault), Closing }

/// 🗃️ Owns the immutable source and at most one strict parser plus its closing frontier.
pub struct CanvasRecordSequence {
    source: ControlledRetirement<String>,
    epoch: u64,
    scan: CanvasRecordCursor,
    span: Option<CanvasRecordSpan>,
    grammar: Option<CanvasBorrowedRecordGrammar>,
    cleanup: Option<Cleanup>,
    phase: Phase,
}

fn pending() -> CanvasRecordSequencePoll {
    CanvasRecordSequencePoll::Advance(CanvasRecordSequenceStep::Pending, Default::default())
}

impl CanvasRecordSequence {
    /// 🛎️ Transfers the original source without duplicating its bytes or rereading its revision.
    pub fn begin(source: &mut Option<String>, epoch: u64, layout: CanvasRecordLayout, depth: u8,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let Some(len) = source.as_ref().map(String::len) else { return Ok(None); };
        let copy = size_of::<Self>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || !effect.performed(1)? {
            return Ok(None);
        }
        let source = source.take().expect("admitted original Canvas source");
        Ok(Some((Self {
            source: ControlledRetirement::retain(source), epoch,
            scan: CanvasRecordCursor::new(layout, epoch, len, depth),
            span: None, grammar: None, cleanup: None, phase: Phase::Scan,
        }, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })))
    }

    /// 🧾 Offers records to a private owner and acknowledges completion only after a valid tail.
    pub fn step(&mut self, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<CanvasRecordSequencePoll, ValueError>
    {
        use CanvasRecordSequencePoll::Advance;
        use CanvasRecordSequenceStep as Step;
        if matches!(self.phase, Phase::Closing) { return self.close_step(effect); }
        if let Some(poll) = self.step_cleanup(effect) { return Ok(poll); }
        let Some(source) = self.source.original() else { return Err(ValueError::invariant("Canvas layer source owner is missing")); };
        match self.phase {
            Phase::Fault(fault) => Ok(Advance(Step::Fault(fault), Default::default())),
            Phase::Complete => Ok(Advance(Step::Complete, Default::default())),
            Phase::Closing => unreachable!("checked above"),
            Phase::Scan => {
                if let Some(span) = self.span {
                    let Some((grammar, progress)) = CanvasBorrowedRecordGrammar::begin(span, effect)? else { return Ok(pending()); };
                    self.grammar = Some(grammar);
                    self.span = None;
                    self.phase = Phase::Parse;
                    return Ok(Advance(Step::Pending, progress));
                }
                let (step, progress) = self.scan.step(self.epoch, source.as_bytes(), effect)?;
                let state = match step {
                    CanvasRecordStep::Record(span) => { self.span = Some(span); Step::Pending }
                    CanvasRecordStep::Pending => Step::Pending,
                    CanvasRecordStep::Complete => { self.phase = Phase::Complete; Step::Complete }
                    CanvasRecordStep::Fault(fault) => {
                        let fault = CanvasRecordSequenceFault::Framing(fault);
                        self.phase = Phase::Fault(fault);
                        Step::Fault(fault)
                    }
                };
                Ok(Advance(state, progress))
            }
            Phase::Parse => {
                let grammar = self.grammar.as_mut().expect("Canvas parser phase owns grammar");
                let (step, progress) = grammar.step(self.epoch, source.as_bytes(), PARSE_UNITS_PER_TURN, control, effect)?;
                let state = match step {
                    CanvasRecordGrammarStep::Pending => Step::Pending,
                    CanvasRecordGrammarStep::Value => { self.phase = Phase::Offer; Step::Pending }
                    CanvasRecordGrammarStep::Fault => {
                        self.phase = Phase::Fault(CanvasRecordSequenceFault::Grammar);
                        Step::Fault(CanvasRecordSequenceFault::Grammar)
                    }
                    CanvasRecordGrammarStep::ChangedSource | CanvasRecordGrammarStep::Finished =>
                        return Err(ValueError::invariant("Canvas parser lost its immutable source frontier").with_retained_progress(progress)),
                };
                Ok(Advance(state, progress))
            }
            Phase::Offer => {
                let grammar = self.grammar.as_mut().expect("Canvas offer phase owns grammar");
                let Some((value, progress)) = grammar.take_value(effect)? else { return Ok(pending()); };
                self.phase = Phase::RetireParser;
                Ok(Advance(Step::PrivateRecord(value), progress))
            }
            Phase::RetireParser => {
                let poll = self.retire_grammar(effect)?;
                if self.grammar.is_none() { self.phase = Phase::Scan; }
                Ok(poll)
            }
        }
    }

    /// 🛑 Stops further offers and retains the parser and source for original controlled close.
    pub fn begin_close(&mut self) {
        self.phase = Phase::Closing;
    }

    /// ♻️ Returns the actual child retirement receipt under the source caller's original effect.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<CanvasRecordSequencePoll, ValueError> {
        use CanvasRecordSequencePoll::{Advance, Retire};
        if !matches!(self.phase, Phase::Closing) {
            return Err(ValueError::invariant("Canvas record sequence close is not admitted"));
        }
        if let Some(poll) = self.step_cleanup(effect) { return Ok(poll); }
        if self.grammar.is_some() {
            return self.retire_grammar(effect);
        }
        if !self.source.terminal_is_empty() {
            let copy = effect.grant().maximum_copy_bytes.min(RETIRE_BODY_BYTES);
            return Ok(Retire(self.source.step(copy, effect)));
        }
        Ok(Advance(CanvasRecordSequenceStep::Closed, Default::default()))
    }

    fn step_cleanup(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Option<CanvasRecordSequencePoll> {
        let cleanup = self.cleanup.as_mut()?;
        if !cleanup.terminal_is_empty() {
            return Some(CanvasRecordSequencePoll::Retire(cleanup.step(effect)));
        }
        self.cleanup = None;
        None
    }

    fn retire_grammar(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<CanvasRecordSequencePoll, ValueError> {
        let grammar = self.grammar.as_mut().expect("Canvas grammar retirement owns the parser");
        let taken = if grammar.retains_value() {
            grammar.take_value(effect)?.map(|(owner, progress)| (Cleanup::Record(owner), progress))
        } else if grammar.retains_error() {
            grammar.take_error(effect)?.map(|(owner, progress)| (Cleanup::Error(owner), progress))
        } else {
            grammar.take_parser(effect)?.map(|(owner, progress)| (Cleanup::Parser(owner), progress))
        };
        let Some((cleanup, progress)) = taken else { return Ok(pending()); };
        if matches!(cleanup, Cleanup::Parser(_)) { self.grammar = None; }
        self.cleanup = Some(cleanup);
        Ok(CanvasRecordSequencePoll::Advance(CanvasRecordSequenceStep::Pending, progress))
    }
}
