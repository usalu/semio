//! 🧱️ Paid XML traversal frames and retained-node events.

use crate::schema::snapshot::retained::{RetainedXmlDocument, RetainedXmlNode, RetainedXmlNodeKind, RETAINED_XML_MAX_NODES};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value_persistent::list::{PagedList, PagedListReleaseFailure, PagedListReleaseOutcome, PagedListReservationFailure, PagedListReservationOutcome};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NodeKind { Element, Text, CData, Comment, ProcessingInstruction }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NodeEvent {
    pub(crate) index: usize,
    pub(crate) kind: NodeKind,
    pub(crate) first_child: Option<usize>,
    pub(crate) next_sibling: Option<usize>,
    pub(crate) first_attribute: usize,
    pub(crate) attribute_count: usize,
}

pub(crate) struct EventTurn {
    pub(crate) event: NodeEvent,
    pub(crate) progress: RetainedCloneProgress,
}

fn classify(index: usize, node: &RetainedXmlNode) -> NodeEvent {
    let (kind, first_child, first_attribute, attribute_count) = match &node.value {
        RetainedXmlNodeKind::Element { first_child, first_attribute, attribute_count, .. } => (NodeKind::Element, *first_child, *first_attribute, *attribute_count),
        RetainedXmlNodeKind::Text { .. } => (NodeKind::Text, None, 0, 0),
        RetainedXmlNodeKind::CData { .. } => (NodeKind::CData, None, 0, 0),
        RetainedXmlNodeKind::Comment { .. } => (NodeKind::Comment, None, 0, 0),
        RetainedXmlNodeKind::ProcessingInstruction { .. } => (NodeKind::ProcessingInstruction, None, 0, 0),
    };
    NodeEvent { index, kind, first_child, next_sibling: node.next_sibling, first_attribute, attribute_count }
}

pub(crate) fn read_event(document: &RetainedXmlDocument, index: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<EventTurn>, ValueError> {
    let demand = event_demand(document, index)?;
    let work = event_work_demand(document, index)?;
    if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(None); }
    let read = document.nodes.get_source_step(index, effect.remaining_work_units()?);
    let actual = u64::try_from(read.work).map_err(|_| ValueError::invariant("XML node lookup Work overflow"))?;
    if !effect.performed(actual)? { return Err(ValueError::invariant("XML node lookup exceeded Work")); }
    let node = read.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("XML retained node disappeared"))?;
    if !effect.performed(1)? { return Err(ValueError::invariant("XML node classification exceeded Work")); }
    Ok(Some(EventTurn { event: classify(index, node), progress: RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }))
}

pub(crate) fn event_demand(document: &RetainedXmlDocument, index: usize) -> Result<RetirementDemand, ValueError> {
    if index >= document.nodes.len() { return Err(ValueError::invariant("XML traversal node index is outside the retained document")); }
    Ok(RetirementDemand { copy_bytes: std::mem::size_of::<NodeEvent>(), depth: document.nodes.next_get_depth_demand(index).map_err(ValueError::from)?, ..Default::default() })
}

pub(crate) fn event_work_demand(document: &RetainedXmlDocument, index: usize) -> Result<u64, ValueError> {
    document.nodes.get_source_work_demand(index).map_err(ValueError::from)?.checked_add(1).ok_or_else(|| ValueError::invariant("XML node Work overflow"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FramePhase { Enter, Children, Exit }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Frame {
    pub(crate) node: usize,
    pub(crate) next_child: Option<usize>,
    pub(crate) phase: FramePhase,
}

pub(crate) struct FrameTurn {
    pub(crate) frame: Frame,
    pub(crate) progress: RetainedCloneProgress,
}

pub(crate) struct FrameStack { frames: PagedList<Frame, RETAINED_XML_MAX_NODES> }

impl FrameStack {
    pub(crate) fn new() -> Self { Self { frames: PagedList::new() } }
    pub(crate) fn is_empty(&self) -> bool { self.frames.is_empty() }
    pub(crate) fn len(&self) -> usize { self.frames.len() }
    pub(crate) fn has_reserved_slot(&self) -> bool { self.frames.has_reserved_slot() }
    pub(crate) fn terminal_is_empty(&self) -> bool { self.frames.terminal_is_empty() }
    pub(crate) fn top_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        let Some(index) = self.frames.len().checked_sub(1) else { return Ok(None); };
        Ok(Some(RetirementDemand { copy_bytes: std::mem::size_of::<Frame>(), depth: self.frames.next_get_depth_demand(index).map_err(ValueError::from)?, ..Default::default() }))
    }
    pub(crate) fn top_work_demand(&self) -> Result<Option<u64>, ValueError> {
        let Some(index) = self.frames.len().checked_sub(1) else { return Ok(None); };
        Ok(Some(self.frames.get_source_work_demand(index).map_err(ValueError::from)?.checked_add(1).ok_or_else(|| ValueError::invariant("XML frame Work overflow"))?))
    }
    pub(crate) fn top(&self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<FrameTurn>, ValueError> {
        let Some(index) = self.frames.len().checked_sub(1) else { return Ok(None); };
        let demand = self.top_demand()?.ok_or_else(|| ValueError::invariant("XML traversal frame disappeared"))?;
        let work = self.frames.get_source_work_demand(index).map_err(ValueError::from)?.checked_add(1).ok_or_else(|| ValueError::invariant("XML frame Work overflow"))?;
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(None); }
        let read = self.frames.get_source_step(index, effect.remaining_work_units()?);
        let actual = u64::try_from(read.work).map_err(|_| ValueError::invariant("XML frame lookup Work overflow"))?;
        if !effect.performed(actual)? { return Err(ValueError::invariant("XML frame lookup exceeded Work")); }
        let frame = read.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("XML traversal frame disappeared"))?;
        if !effect.performed(1)? { return Err(ValueError::invariant("XML frame copy exceeded Work")); }
        let frame = *frame;
        Ok(Some(FrameTurn { frame, progress: RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }))
    }
    pub(crate) fn reserve_demand(&self) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand {
            copy_bytes: self.frames.next_reserve_copy_byte_demand().map_err(ValueError::from)?,
            capacity_bytes: self.frames.next_allocation_bytes().map_err(ValueError::from)?,
            depth: self.frames.next_reserve_depth_demand().map_err(ValueError::from)?,
            ..Default::default()
        })
    }
    pub(crate) fn reserve(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<PagedListReservationOutcome<RetainedCloneProgress>, PagedListReservationFailure> {
        self.frames.reserve_one_funded(effect)
    }
    pub(crate) fn reserve_work_demand(&self) -> Result<u64, ValueError> { self.frames.reserve_one_work_demand().map_err(ValueError::from) }
    pub(crate) fn push_demand(&self) -> Result<RetirementDemand, ValueError> { self.frames.push_reserved_source_demand().map_err(ValueError::from) }
    pub(crate) fn push_work_demand(&self) -> Result<u64, ValueError> { self.frames.push_reserved_source_work_demand().map_err(ValueError::from) }
    pub(crate) fn push(&mut self, frame: &mut Option<Frame>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        self.frames.push_reserved_effect(frame, effect)
    }
    pub(crate) fn pop_demand(&self) -> Result<RetirementDemand, ValueError> { self.frames.pop_source_demand().map_err(ValueError::from) }
    pub(crate) fn pop_work_demand(&self) -> Result<u64, ValueError> { self.frames.pop_source_work_demand().map_err(ValueError::from) }
    pub(crate) fn pop(&mut self, frame: &mut Option<Frame>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        self.frames.pop_source_step(frame, effect)
    }
    pub(crate) fn release_demand(&self) -> Result<RetirementDemand, ValueError> { self.frames.next_release_demand().map_err(ValueError::from) }
    pub(crate) fn release(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<PagedListReleaseOutcome, PagedListReleaseFailure> {
        self.frames.release_empty_page(effect)
    }
    pub(crate) fn close_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if self.terminal_is_empty() { return Ok((RetirementDemand::default(), 0)); }
        if !self.is_empty() {
            let work = self.pop_work_demand()?.checked_add(1).ok_or_else(|| ValueError::invariant("XML frame retirement Work overflow"))?;
            return Ok((self.pop_demand()?, work));
        }
        Ok((self.release_demand()?, 1))
    }
    pub(crate) fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.terminal_is_empty() { return Ok(Some(Default::default())); }
        let (demand, work) = self.close_demand()?;
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(None); }
        if !self.is_empty() {
            let remaining = effect.remaining_work_units()?.checked_sub(1).ok_or_else(|| ValueError::invariant("XML frame retirement Work is absent"))?;
            let grant = effect.grant();
            let mut frame = None;
            let step = { let mut nested = effect.nested_within(grant, remaining); self.pop(&mut frame, &mut nested) }.result?;
            if frame.is_some() && !effect.performed(1)? { return Err(ValueError::invariant("XML frame retirement exceeded Work")); }
            return Ok(Some(step.progress()));
        }
        match self.release(effect).result.map_err(|failure| match failure { PagedListReleaseFailure::Work(error) => error, PagedListReleaseFailure::Release(error) => ValueError::from(error) })? {
            PagedListReleaseOutcome::Denied => Ok(None),
            PagedListReleaseOutcome::Ready(progress) => Ok(Some(RetainedCloneProgress { copied_items: usize::from(progress.progressed), copied_bytes: demand.copy_bytes, released_bytes: progress.released_allocation_bytes, ..Default::default() })),
        }
    }
}

#[cfg(test)]
mod tests {
use super::{classify, event_work_demand, read_event, Frame, FramePhase, NodeKind};
use super::super::transition::{accept_child, step, Transition};
use crate::schema::snapshot::retained::RetainedXmlDocument;
use crate::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneStep}, retirement::{admit_owned_retirement, owned_retirement_birth_bytes}};

#[test]
fn retained_xml_events_preserve_child_and_sibling_links() {
    let row = include_str!("../🧪️fixtures/🔣️.tsv").lines().nth(4).unwrap();
    let hex = row.split('\t').next().unwrap();
    let bytes: Vec<_> = hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
    let text = String::from_utf8(bytes).unwrap();
    let source = xml_document_from_text(&text).unwrap();
    let document = RetainedXmlDocument::try_from_document(&source).unwrap();
    let root_index = document.root.unwrap();
    let root = classify(root_index, document.nodes.get(root_index).unwrap());
    assert_eq!(root.kind, NodeKind::Element);
    let path_index = root.first_child.unwrap();
    let path = classify(path_index, document.nodes.get(path_index).unwrap());
    assert_eq!(path.kind, NodeKind::Element);
    assert_eq!(path.first_child, None);
    assert_eq!(path.attribute_count, 1);
    let group_index = path.next_sibling.unwrap();
    let group = classify(group_index, document.nodes.get(group_index).unwrap());
    assert_eq!(group.kind, NodeKind::Element);
    let text_index = group.first_child.unwrap();
    assert_eq!(classify(text_index, document.nodes.get(text_index).unwrap()).kind, NodeKind::Text);
    let mut parent = Frame { node: root_index, next_child: None, phase: FramePhase::Enter };
    assert_eq!(step(&mut parent, root).unwrap(), Transition::Open);
    assert_eq!(step(&mut parent, root).unwrap(), Transition::NeedChild(path_index));
    let unchanged = parent;
    assert!(step(&mut parent, path).is_err());
    assert!(accept_child(&mut parent, path_index, group).is_err());
    assert_eq!(parent, unchanged);
    let mut child = accept_child(&mut parent, path_index, path).unwrap();
    assert_eq!(step(&mut child, path).unwrap(), Transition::Empty);
    assert_eq!(step(&mut child, path).unwrap(), Transition::Pop);
    assert_eq!(step(&mut parent, root).unwrap(), Transition::NeedChild(group_index));
    let mut group_frame = accept_child(&mut parent, group_index, group).unwrap();
    assert_eq!(step(&mut group_frame, group).unwrap(), Transition::Open);
    assert_eq!(step(&mut group_frame, group).unwrap(), Transition::NeedChild(text_index));
    let text = classify(text_index, document.nodes.get(text_index).unwrap());
    let mut text_frame = accept_child(&mut group_frame, text_index, text).unwrap();
    assert_eq!(step(&mut text_frame, text).unwrap(), Transition::Leaf);
    assert_eq!(step(&mut text_frame, text).unwrap(), Transition::Pop);
    assert_eq!(step(&mut group_frame, group).unwrap(), Transition::Close);
    assert_eq!(step(&mut group_frame, group).unwrap(), Transition::Pop);
    assert_eq!(step(&mut parent, root).unwrap(), Transition::Close);
    assert_eq!(step(&mut parent, root).unwrap(), Transition::Pop);
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d4e), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let quote = event_work_demand(&document, root_index).unwrap();
    let lookup = document.nodes.get_source_work_demand(root_index).unwrap();
    let actual_lookup = document.nodes.get_source_step(root_index, lookup).work;
    caller.turn(stock, |cx| {
        let (turn, work) = cx.with_original_effect(stock, |_, effect| {
            let grant = effect.grant();
            let mut short = effect.nested_within(grant, quote - 1);
            read_event(&document, root_index, &mut short)
        })?.expect("original effect");
        assert!(turn.unwrap().is_none());
        assert_eq!(work, 0);
        Ok(())
    }).unwrap();
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock };
    caller.turn(stock, |cx| {
        if let Some((turn, work)) = cx.with_original_effect(denied, |_, effect| read_event(&document, root_index, effect))? {
            assert!(turn.unwrap().is_none());
            assert_eq!(work, 0);
        }
        Ok(())
    }).unwrap();
    caller.turn(stock, |cx| {
        let (turn, work) = cx.with_original_effect(stock, |_, effect| read_event(&document, root_index, effect))?.expect("original effect");
        assert_eq!(work, actual_lookup + 1);
        let turn = turn.unwrap().expect("funded node read");
        assert_eq!(turn.event, root);
        cx.consume_retained(turn.progress)?;
        Ok(())
    }).unwrap();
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

#[cfg(test)]
mod funded_tests {
use super::{Frame, FramePhase, FrameStack};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_framework_value_persistent::list::{PagedListReleaseOutcome, PagedListReservationOutcome};

#[test]
fn frame_stack_requires_real_grants_and_retires_its_pages() {
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d4c), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut stack = FrameStack::new();
    let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..stock };
    caller.turn(stock, |cx| {
        let (turn, _) = cx.with_original_effect(denied, |_, effect| stack.reserve(effect))?.expect("original effect");
        assert!(matches!(turn.result.unwrap(), PagedListReservationOutcome::Denied));
        Ok(())
    }).unwrap();
    assert!(!stack.has_reserved_slot());
    caller.turn(stock, |cx| {
        let (turn, _) = cx.with_original_effect(stock, |_, effect| stack.reserve(effect))?.expect("original effect");
        let PagedListReservationOutcome::Ready(progress) = turn.result.unwrap() else { panic!("funded reservation denied") };
        cx.consume_retained(progress)?;
        Ok(())
    }).unwrap();
    let mut input = Some(Frame { node: 7, next_child: None, phase: FramePhase::Enter });
    caller.turn(stock, |cx| {
        let (turn, _) = cx.with_original_effect(stock, |_, effect| stack.push(&mut input, effect))?.expect("original effect");
        let progress = turn.result.unwrap();
        assert!(matches!(progress, RetainedCloneStep::Complete(_)));
        cx.consume_retained(progress.progress())?;
        Ok(())
    }).unwrap();
    assert!(input.is_none());
    caller.turn(stock, |cx| {
        let (turn, _) = cx.with_original_effect(stock, |_, effect| stack.top(effect))?.expect("original effect");
        let turn = turn.unwrap().expect("funded frame read");
        assert_eq!(turn.frame.node, 7);
        cx.consume_retained(turn.progress)?;
        Ok(())
    }).unwrap();
    let mut output = None;
    caller.retirement_turn(stock, |cx| {
        let (turn, _) = cx.with_original_effect(stock, |_, effect| stack.pop(&mut output, effect))?.expect("original effect");
        let progress = turn.result.unwrap();
        assert!(matches!(progress, RetainedCloneStep::Complete(_)));
        cx.consume_retained(progress.progress())?;
        Ok(())
    }).unwrap();
    assert_eq!(output.unwrap().node, 7);
    for _ in 0..1_000 {
        if stack.terminal_is_empty() { break; }
        let demand = stack.release_demand().unwrap();
        caller.retirement_turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| stack.release(effect))?.expect("original effect");
            let PagedListReleaseOutcome::Ready(progress) = turn.result.unwrap() else { panic!("funded release denied") };
            cx.consume_retained(RetainedCloneProgress { copied_items: usize::from(progress.progressed), copied_bytes: demand.copy_bytes, released_bytes: progress.released_allocation_bytes, ..Default::default() })?;
            Ok(())
        }).unwrap();
    }
    assert!(stack.terminal_is_empty());
    caller.retire(stock);
}

#[test]
fn cancellation_retires_live_frames_and_pages() {
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d52), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut stack = FrameStack::new();
    caller.turn(stock, |cx| {
        let (turn, _) = cx.with_original_effect(stock, |_, effect| stack.reserve(effect))?.expect("original effect");
        let PagedListReservationOutcome::Ready(progress) = turn.result.unwrap() else { panic!("reservation") };
        cx.consume_retained(progress)?;
        Ok(())
    }).unwrap();
    let mut input = Some(Frame { node: 7, next_child: Some(8), phase: FramePhase::Children });
    caller.turn(stock, |cx| {
        let (turn, _) = cx.with_original_effect(stock, |_, effect| stack.push(&mut input, effect))?.expect("original effect");
        cx.consume_retained(turn.result.unwrap().progress())?;
        Ok(())
    }).unwrap();
    for _ in 0..1_000 {
        if stack.terminal_is_empty() { break; }
        caller.retirement_turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| stack.close_step(effect))?.expect("original effect");
            cx.consume_retained(turn.unwrap().expect("funded frame close"))?;
            Ok(())
        }).unwrap();
    }
    assert!(stack.terminal_is_empty());
    caller.retire(stock);
}

}
