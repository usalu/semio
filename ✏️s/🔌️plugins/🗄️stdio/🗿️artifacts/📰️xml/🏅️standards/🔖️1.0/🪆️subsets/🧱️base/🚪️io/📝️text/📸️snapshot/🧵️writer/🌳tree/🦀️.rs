//! 🌳 Work-funded iterative retained XML tree emission.

use super::{closing::ClosingCursor, closing_width::ClosingWidthCursor, escape::EscapeTurn, frames::{event_demand, event_work_demand, read_event, Frame, FramePhase, FrameStack, NodeEvent, NodeKind}, instruction::InstructionCursor, leaf::LeafCursor, opening::OpeningCursor};
use crate::schema::snapshot::retained::RetainedXmlDocument;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError};
use semio_framework_value_persistent::list::{PagedListReservationFailure, PagedListReservationOutcome};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { ReadRoot, Start, Width, Opening, Leaf, Instruction, Child, Reserve, Push, Closing, After, Pop, Resume, Done }

pub(crate) struct TreeCursor {
    root: usize, column: usize, phase: Phase, stack: FrameStack, parent: Option<Frame>, event: Option<NodeEvent>, child: Option<NodeEvent>,
    width: Option<ClosingWidthCursor>, opening: Option<OpeningCursor>, leaf: Option<LeafCursor>, instruction: Option<InstructionCursor>, closing: Option<ClosingCursor>,
}

impl TreeCursor {
    pub(crate) fn new(root: usize, column: usize) -> Self {
        Self { root, column, phase: Phase::ReadRoot, stack: FrameStack::new(), parent: None, event: None, child: None, width: None, opening: None, leaf: None, instruction: None, closing: None }
    }
    pub(crate) fn is_done(&self) -> bool { self.phase == Phase::Done }
    pub(crate) fn column(&self) -> usize { self.column }
    pub(crate) fn terminal_is_empty(&self) -> bool { self.stack.terminal_is_empty() }
    pub(crate) fn close_demand(&self) -> Result<(RetirementDemand, u64), ValueError> { self.stack.close_demand() }
    pub(crate) fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> { self.stack.close_step(effect) }

    pub(crate) fn next_demand(&self, document: &RetainedXmlDocument) -> Result<(RetirementDemand, u64), ValueError> {
        let nested = match self.phase {
            Phase::ReadRoot => Some((event_demand(document, self.root)?, event_work_demand(document, self.root)?)),
            Phase::Width if !self.width.as_ref().unwrap().is_done() => Some(self.width.as_ref().unwrap().next_demand(document)?),
            Phase::Opening if !self.opening.as_ref().unwrap().is_done() => Some(self.opening.as_ref().unwrap().next_demand(document)?),
            Phase::Leaf if !self.leaf.as_ref().unwrap().is_done() => Some(self.leaf.as_ref().unwrap().next_demand(document)?),
            Phase::Instruction if !self.instruction.as_ref().unwrap().is_done() => Some(self.instruction.as_ref().unwrap().next_demand(document)?),
            Phase::Closing if !self.closing.as_ref().unwrap().is_done() => Some(self.closing.as_ref().unwrap().next_demand(document)?),
            Phase::Child => { let index = self.parent.as_ref().and_then(|frame| frame.next_child).ok_or_else(|| ValueError::invariant("XML child disappeared"))?; let mut demand = event_demand(document, index)?; demand.copy_bytes = demand.copy_bytes.checked_add(std::mem::size_of::<Option<usize>>()).ok_or_else(|| ValueError::invariant("XML child copy overflow"))?; Some((demand, event_work_demand(document, index)?)) },
            Phase::Reserve if !self.stack.has_reserved_slot() => Some((self.stack.reserve_demand()?, self.stack.reserve_work_demand()?)),
            Phase::Push => Some((self.stack.push_demand()?, self.stack.push_work_demand()?)),
            Phase::Pop => Some((self.stack.pop_demand()?, self.stack.pop_work_demand()?)),
            Phase::Done => return Ok((RetirementDemand::default(), 0)),
            _ => None,
        };
        match nested { Some((demand, work)) => Ok((demand, work.checked_add(if self.emitter_active() { 33 } else { 32 }).ok_or_else(|| ValueError::invariant("XML tree Work overflow"))?)), None => Ok((RetirementDemand { copy_bytes: self.state_copy_bytes()?, ..Default::default() }, 32)) }
    }

    pub(crate) fn advance_vec(&mut self, document: &RetainedXmlDocument, output: &mut Vec<u8>, maximum_output_bytes: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<EscapeTurn>, ValueError> {
        if self.is_done() { return Ok(Some(EscapeTurn { written: 0, progress: Default::default() })); }
        if output.len() > maximum_output_bytes { return Err(ValueError::invariant("XML output page exceeds its logical limit")); }
        if self.emitter_active() && output.len() == output.capacity().min(maximum_output_bytes) { return Ok(None); }
        let (demand, work) = self.next_demand(document)?;
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(None); }
        let remaining = effect.remaining_work_units()?.checked_sub(32).ok_or_else(|| ValueError::invariant("XML tree state Work is absent"))?;
        let grant = effect.grant();
        let mut progress = RetainedCloneProgress::default();
        match self.phase {
            Phase::ReadRoot | Phase::Child => {
                let index = if self.phase == Phase::ReadRoot { self.root } else { self.parent.as_ref().and_then(|frame| frame.next_child).ok_or_else(|| ValueError::invariant("XML child disappeared"))? };
                let turn = { let mut nested = effect.nested_within(grant, remaining); read_event(document, index, &mut nested)? }.ok_or_else(|| ValueError::invariant("quoted XML event made no progress"))?;
                progress = turn.progress;
                if !effect.performed(32)? { return Err(ValueError::invariant("XML tree state exceeded Work").with_retained_progress(progress)); }
                if self.phase == Phase::ReadRoot { self.event = Some(turn.event); self.phase = Phase::Start; }
                else { progress.copied_bytes = progress.copied_bytes.checked_add(std::mem::size_of::<Option<usize>>()).ok_or_else(|| ValueError::invariant("XML child copy overflow").with_retained_progress(progress))?; self.parent.as_mut().unwrap().next_child = turn.event.next_sibling; self.child = Some(turn.event); self.phase = Phase::Reserve; }
            }
            Phase::Width if !self.width.as_ref().unwrap().is_done() => {
                progress = { let mut nested = effect.nested_within(grant, remaining); self.width.as_mut().unwrap().advance(document, &mut nested)? }.ok_or_else(|| ValueError::invariant("quoted XML width made no progress"))?;
                if !effect.performed(32)? { return Err(ValueError::invariant("XML tree state exceeded Work").with_retained_progress(progress)); }
            }
            Phase::Opening | Phase::Leaf | Phase::Instruction | Phase::Closing if self.emitter_active() => {
                let before = output.len();
                let available = output.capacity().min(maximum_output_bytes).saturating_sub(before);
                let nested_minimum = work.checked_sub(33).ok_or_else(|| ValueError::invariant("XML emitter Work quote is inconsistent"))?;
                let extra = remaining.saturating_sub(nested_minimum);
                let scan_budget = (extra / 2 + extra % 2).min(u64::try_from(available).unwrap_or(u64::MAX));
                let end = before.saturating_add(usize::try_from(scan_budget).unwrap_or(usize::MAX)).min(maximum_output_bytes);
                let turn = {
                    let mut nested = effect.nested_within(grant, remaining - scan_budget);
                    match self.phase {
                        Phase::Opening => self.opening.as_mut().unwrap().advance_vec(document, output, end, &mut nested),
                        Phase::Leaf => self.leaf.as_mut().unwrap().advance_vec(document, output, end, &mut nested),
                        Phase::Instruction => self.instruction.as_mut().unwrap().advance_vec(document, output, end, &mut nested),
                        Phase::Closing => self.closing.as_mut().unwrap().advance_vec(document, output, end, &mut nested),
                        _ => unreachable!(),
                    }
                }.map_err(|error| {
                    let mut progress = error.retained_progress();
                    let written = output.len().saturating_sub(before);
                    progress.copied_items = progress.copied_items.max(usize::from(written > 0));
                    progress.copied_bytes = progress.copied_bytes.max(written);
                    error.with_retained_progress(progress)
                })?.ok_or_else(|| ValueError::invariant("quoted XML emission made no progress"))?;
                let scan = u64::try_from(turn.written).map_err(|_| ValueError::invariant("XML output Work overflow").with_retained_progress(turn.progress))?;
                if !effect.performed(32 + scan)? { return Err(ValueError::invariant("XML tree state exceeded Work").with_retained_progress(turn.progress)); }
                for byte in &output[before..before + turn.written] { self.column = if *byte == b'\n' { 0 } else { self.column.checked_add(1).ok_or_else(|| ValueError::invariant("XML column overflow").with_retained_progress(turn.progress))? }; }
                if self.phase == Phase::Opening && self.column != self.opening.as_ref().unwrap().column() { return Err(ValueError::invariant("XML opening column diverged").with_retained_progress(turn.progress)); }
                return Ok(Some(turn));
            }
            Phase::Reserve if !self.stack.has_reserved_slot() => {
                let turn = { let mut nested = effect.nested_within(grant, remaining); self.stack.reserve(&mut nested) };
                match turn.result {
                    Ok(PagedListReservationOutcome::Denied) => return Ok(None),
                    Ok(PagedListReservationOutcome::Ready(value)) => progress = value,
                    Err(PagedListReservationFailure::Work(error)) => return Err(error),
                    Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => return Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress { copied_items: usize::from(copied_bytes > 0 || error.allocated_bytes > 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() })),
                }
                if !effect.performed(32)? { return Err(ValueError::invariant("XML tree state exceeded Work").with_retained_progress(progress)); }
                if self.stack.has_reserved_slot() { self.phase = Phase::Push; }
            }
            Phase::Push => {
                let step = { let mut nested = effect.nested_within(grant, remaining); self.stack.push(&mut self.parent, &mut nested) }.result?;
                progress = step.progress();
                if !effect.performed(32)? { return Err(ValueError::invariant("XML tree state exceeded Work").with_retained_progress(progress)); }
                if matches!(step, RetainedCloneStep::Complete(_)) { self.event = self.child.take(); self.phase = Phase::Start; }
            }
            Phase::Pop => {
                let step = { let mut nested = effect.nested_within(grant, remaining); self.stack.pop(&mut self.parent, &mut nested) }.result?;
                progress = step.progress();
                if !effect.performed(32)? { return Err(ValueError::invariant("XML tree state exceeded Work").with_retained_progress(progress)); }
                if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = Phase::Resume; }
            }
            _ => {
                if !effect.performed(32)? { return Err(ValueError::invariant("XML tree state exceeded Work")); }
                let copied = self.state_copy_bytes()?;
                if copied != 0 { progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() }; }
                self.phase = match self.phase {
                    Phase::Start => {
                        let event = self.event.ok_or_else(|| ValueError::invariant("XML event disappeared"))?;
                        match event.kind {
                            NodeKind::Element => { self.width = Some(ClosingWidthCursor::new(event.index, event.first_child)); Phase::Width },
                            NodeKind::Text | NodeKind::CData | NodeKind::Comment => { self.leaf = Some(LeafCursor::new(event.index, event.kind)?); Phase::Leaf },
                            NodeKind::ProcessingInstruction => { self.instruction = Some(InstructionCursor::new(event.index)); Phase::Instruction },
                        }
                    }
                    Phase::Width => {
                        let event = self.event.ok_or_else(|| ValueError::invariant("XML event disappeared"))?;
                        let width = self.width.as_ref().and_then(ClosingWidthCursor::width).ok_or_else(|| ValueError::invariant("XML closing width disappeared"))?;
                        self.opening = Some(OpeningCursor::new(event.index, event.first_attribute, event.attribute_count, event.first_child.is_none(), self.stack.len(), self.column, width)?);
                        Phase::Opening
                    }
                    Phase::Opening => {
                        let event = self.event.ok_or_else(|| ValueError::invariant("XML event disappeared"))?;
                        if event.first_child.is_none() { Phase::After } else { self.parent = Some(Frame { node: event.index, next_child: event.first_child, phase: FramePhase::Children }); Phase::Child }
                    }
                    Phase::Leaf | Phase::Instruction | Phase::Closing => { self.parent = None; Phase::After },
                    Phase::Reserve => Phase::Push,
                    Phase::After => if self.stack.is_empty() { Phase::Done } else { Phase::Pop },
                    Phase::Resume => { let parent = self.parent.as_ref().ok_or_else(|| ValueError::invariant("XML parent disappeared"))?; if parent.next_child.is_some() { Phase::Child } else { self.closing = Some(ClosingCursor::new(parent.node)); Phase::Closing } },
                    _ => return Err(ValueError::invariant("XML tree state is inconsistent")),
                };
            }
        }
        Ok(Some(EscapeTurn { written: 0, progress }))
    }

    fn emitter_active(&self) -> bool {
        match self.phase {
            Phase::Opening => !self.opening.as_ref().unwrap().is_done(),
            Phase::Leaf => !self.leaf.as_ref().unwrap().is_done(),
            Phase::Instruction => !self.instruction.as_ref().unwrap().is_done(),
            Phase::Closing => !self.closing.as_ref().unwrap().is_done(),
            _ => false,
        }
    }

    fn state_copy_bytes(&self) -> Result<usize, ValueError> {
        Ok(match self.phase {
            Phase::Start => match self.event.ok_or_else(|| ValueError::invariant("XML event disappeared"))?.kind { NodeKind::Element => std::mem::size_of::<usize>() + std::mem::size_of::<Option<usize>>(), _ => std::mem::size_of::<usize>() },
            Phase::Width if self.width.as_ref().is_some_and(ClosingWidthCursor::is_done) => 6 * std::mem::size_of::<usize>() + std::mem::size_of::<bool>(),
            Phase::Opening if self.opening.as_ref().is_some_and(OpeningCursor::is_done) && self.event.is_some_and(|event| event.first_child.is_some()) => std::mem::size_of::<usize>() + std::mem::size_of::<Option<usize>>(),
            Phase::Resume if self.parent.as_ref().is_some_and(|parent| parent.next_child.is_none()) => std::mem::size_of::<usize>(),
            _ => 0,
        })
    }
}

#[cfg(test)]
mod tests {
use super::TreeCursor;
use crate::schema::snapshot::retained::RetainedXmlDocument;
use crate::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneStep}, retirement::{admit_owned_retirement, owned_retirement_birth_bytes}};

#[test]
fn retained_svg_tree_matches_the_canonical_fixture() {
    let row = include_str!("../🧪️fixtures/🔣️.tsv").lines().next().unwrap();
    let mut fields = row.split('\t');
    let decode = |hex: &str| hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect::<Vec<_>>();
    let input = decode(fields.next().unwrap());
    let expected = decode(fields.next().unwrap());
    let source = xml_document_from_text(std::str::from_utf8(&input).unwrap()).unwrap();
    let document = RetainedXmlDocument::try_from_document(&source).unwrap();
    let mut cursor = TreeCursor::new(document.root.unwrap(), 0);
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d54), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut actual = Vec::new();
    for _ in 0..1_000_000 {
        if cursor.is_done() { break; }
        let mut page = Vec::with_capacity(2);
        caller.turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance_vec(&document, &mut page, 1, effect))?.expect("original effect");
            cx.consume_retained(turn.unwrap().expect("funded tree advance").progress)?;
            Ok(())
        }).unwrap();
        actual.extend_from_slice(&page);
    }
    assert!(cursor.is_done());
    assert_eq!(actual, expected);
    for _ in 0..100_000 {
        if cursor.terminal_is_empty() { break; }
        caller.retirement_turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.close_step(effect))?.expect("original effect");
            cx.consume_retained(turn.unwrap().expect("funded tree close"))?;
            Ok(())
        }).unwrap();
    }
    assert!(cursor.terminal_is_empty());
    caller.retire(stock);
    let birth = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: owned_retirement_birth_bytes::<RetainedXmlDocument>(), maximum_release_bytes: 0, maximum_depth: 2 };
    let (mut owner, _) = admit_owned_retirement(document, birth).map_err(|(error, _)| error).unwrap();
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let demand = owner.next_demand(0).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
        if matches!(owner.close_step(grant).unwrap(), RetainedCloneStep::Complete(_)) { break; }
    }
    assert!(owner.terminal_is_empty());
}

}
