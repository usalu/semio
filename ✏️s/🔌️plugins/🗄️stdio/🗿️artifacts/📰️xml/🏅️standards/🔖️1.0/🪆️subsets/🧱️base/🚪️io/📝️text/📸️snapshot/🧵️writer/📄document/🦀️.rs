//! 📄 Work-funded canonical retained XML document emission.

use super::{declaration::{DeclarationCursor, METADATA_COPY_BYTES as DECLARATION_METADATA_BYTES}, doctype::{DoctypeCursor, METADATA_COPY_BYTES as DOCTYPE_METADATA_BYTES}, escape::EscapeTurn, literal::LiteralCursor, tree::TreeCursor};
use crate::schema::snapshot::retained::RetainedXmlDocument;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};

#[derive(Clone, Copy)]
struct Metadata { declaration: bool, doctype_position: Option<u64>, prolog_len: usize, root: Option<usize>, epilog_len: usize }
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Start, Declaration, Prolog, PrologLookup, Doctype, NewlineDoctype, Tree, TreeClose, NewlineProlog, Epilog, NewlineEpilog, EpilogLookup, Done }
#[derive(Clone, Copy)]
enum TreeReturn { Prolog, Root, Epilog }

/// 📤️ One bounded output turn and its original retained progress.
pub struct XmlWriteTurn { pub written: usize, pub progress: RetainedCloneProgress }

/// 🧵️ Owns resumable canonical emission; every turn must supply the same immutable retained document and revision.
pub struct XmlWriteCursor {
    phase: Phase, metadata: Option<Metadata>, prolog: usize, epilog: usize, doctype_written: bool, has_output: bool, column: usize, closing: bool,
    declaration: Option<DeclarationCursor>, doctype: Option<DoctypeCursor>, tree: Option<TreeCursor>, tree_return: TreeReturn, literal: LiteralCursor,
}

impl XmlWriteCursor {
    pub fn new() -> Self {
        Self { phase: Phase::Start, metadata: None, prolog: 0, epilog: 0, doctype_written: false, has_output: false, column: 0, closing: false, declaration: None, doctype: None, tree: None, tree_return: TreeReturn::Root, literal: LiteralCursor::new(b"") }
    }
    pub fn is_done(&self) -> bool { self.phase == Phase::Done }
    pub fn terminal_is_empty(&self) -> bool { self.tree.as_ref().map_or(true, TreeCursor::terminal_is_empty) }
    pub fn close_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.closing { return Ok((RetirementDemand::default(), 1)); }
        if self.terminal_is_empty() { return Ok((RetirementDemand::default(), 0)); }
        self.tree.as_ref().unwrap().close_demand()
    }
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.closing {
            if effect.grant().maximum_items == 0 || !effect.funds(RetirementDemand::default(), 1)? { return Ok(None); }
            if !effect.performed(1)? { return Err(ValueError::invariant("XML document close state exceeded Work")); }
            self.closing = true;
            return Ok(Some(Default::default()));
        }
        if self.terminal_is_empty() { return Ok(Some(Default::default())); }
        self.tree.as_mut().unwrap().close_step(effect)
    }

    fn emitter_active(&self) -> bool {
        match self.phase {
            Phase::Declaration => !self.declaration.as_ref().unwrap().is_done(),
            Phase::Doctype => !self.doctype.as_ref().unwrap().is_done(),
            Phase::Tree => !self.tree.as_ref().unwrap().is_done(),
            Phase::NewlineDoctype | Phase::NewlineProlog | Phase::NewlineEpilog => !self.literal.is_done(),
            _ => false,
        }
    }

    pub fn next_demand(&self, document: &RetainedXmlDocument) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing { return Err(ValueError::invariant("XML document writer is closing")); }
        let nested = match self.phase {
            Phase::Start => return Ok((RetirementDemand { copy_bytes: std::mem::size_of::<Metadata>() + if document.declaration.is_some() { DECLARATION_METADATA_BYTES } else { 0 }, ..Default::default() }, 32)),
            Phase::Prolog if !self.doctype_written && self.metadata.is_some_and(|metadata| metadata.doctype_position == Some(self.prolog as u64)) => return Ok((RetirementDemand { copy_bytes: DOCTYPE_METADATA_BYTES, ..Default::default() }, 32)),
            Phase::Prolog if self.metadata.is_some_and(|metadata| self.prolog >= metadata.prolog_len && metadata.root.is_some()) => return Ok((RetirementDemand { copy_bytes: 2 * std::mem::size_of::<usize>(), ..Default::default() }, 32)),
            Phase::Declaration if self.emitter_active() => Some(self.declaration.as_ref().unwrap().next_demand(document)?),
            Phase::Doctype if self.emitter_active() => Some(self.doctype.as_ref().unwrap().next_demand(document)?),
            Phase::Tree if self.emitter_active() => Some(self.tree.as_ref().unwrap().next_demand(document)?),
            Phase::NewlineDoctype | Phase::NewlineProlog | Phase::NewlineEpilog if self.emitter_active() => Some((RetirementDemand { copy_bytes: 1, ..Default::default() }, 3)),
            Phase::TreeClose if !self.tree.as_ref().unwrap().terminal_is_empty() => Some(self.tree.as_ref().unwrap().close_demand()?),
            Phase::PrologLookup => Some((RetirementDemand { copy_bytes: 2 * std::mem::size_of::<usize>(), depth: document.prolog.next_get_depth_demand(self.prolog).map_err(ValueError::from)?, ..Default::default() }, document.prolog.get_source_work_demand(self.prolog).map_err(ValueError::from)?)),
            Phase::EpilogLookup => Some((RetirementDemand { copy_bytes: 2 * std::mem::size_of::<usize>(), depth: document.epilog.next_get_depth_demand(self.epilog).map_err(ValueError::from)?, ..Default::default() }, document.epilog.get_source_work_demand(self.epilog).map_err(ValueError::from)?)),
            Phase::Done => return Ok((RetirementDemand::default(), 0)),
            _ => None,
        };
        match nested { Some((demand, work)) => Ok((demand, work.checked_add(if self.emitter_active() { 33 } else { 32 }).ok_or_else(|| ValueError::invariant("XML document Work overflow"))?)), None => Ok((RetirementDemand::default(), 32)) }
    }

    pub fn advance_vec(&mut self, document: &RetainedXmlDocument, output: &mut Vec<u8>, maximum_output_bytes: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<XmlWriteTurn>, ValueError> {
        if self.closing { return Err(ValueError::invariant("XML document writer is closing")); }
        if self.is_done() { return Ok(Some(XmlWriteTurn { written: 0, progress: Default::default() })); }
        if output.len() > maximum_output_bytes { return Err(ValueError::invariant("XML output page exceeds its logical limit")); }
        if self.emitter_active() && output.len() == output.capacity().min(maximum_output_bytes) { return Ok(None); }
        let (demand, work) = self.next_demand(document)?;
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(None); }
        let remaining = effect.remaining_work_units()?.checked_sub(32).ok_or_else(|| ValueError::invariant("XML document state Work is absent"))?;
        let grant = effect.grant();
        let mut progress = RetainedCloneProgress::default();
        match self.phase {
            Phase::Start => {
                if !effect.performed(32)? { return Err(ValueError::invariant("XML document state exceeded Work")); }
                let metadata = Metadata { declaration: document.declaration.is_some(), doctype_position: document.doctype.as_ref().map(|doctype| doctype.prolog_position), prolog_len: document.prolog.len(), root: document.root, epilog_len: document.epilog.len() };
                if metadata.doctype_position.is_some_and(|position| position > metadata.prolog_len as u64) { return Err(ValueError::invariant("XML doctype position exceeds prolog")); }
                self.metadata = Some(metadata);
                progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                self.phase = if metadata.declaration { self.declaration = Some(DeclarationCursor::new(document).map_err(|error| error.with_retained_progress(progress))?); Phase::Declaration } else { Phase::Prolog };
            }
            Phase::PrologLookup | Phase::EpilogLookup => {
                let (list, index) = if self.phase == Phase::PrologLookup { (&document.prolog, self.prolog) } else { (&document.epilog, self.epilog) };
                let read = list.get_source_step(index, remaining);
                let actual = u64::try_from(read.work).map_err(|_| ValueError::invariant("XML boundary Work overflow"))?;
                if !effect.performed(actual)? { return Err(ValueError::invariant("XML boundary lookup exceeded Work")); }
                let node = *read.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("XML boundary disappeared"))?;
                if !effect.performed(32)? { return Err(ValueError::invariant("XML document state exceeded Work")); }
                self.tree = Some(TreeCursor::new(node, self.column));
                self.tree_return = if self.phase == Phase::PrologLookup { TreeReturn::Prolog } else { TreeReturn::Epilog };
                self.phase = Phase::Tree;
                progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            }
            Phase::TreeClose if !self.tree.as_ref().unwrap().terminal_is_empty() => {
                progress = { let mut nested = effect.nested_within(grant, remaining); self.tree.as_mut().unwrap().close_step(&mut nested)? }.ok_or_else(|| ValueError::invariant("quoted XML tree close made no progress"))?;
                if !effect.performed(32)? { return Err(ValueError::invariant("XML document state exceeded Work").with_retained_progress(progress)); }
            }
            Phase::Declaration | Phase::Doctype | Phase::Tree | Phase::NewlineDoctype | Phase::NewlineProlog | Phase::NewlineEpilog if self.emitter_active() => {
                let before = output.len();
                let available = output.capacity().min(maximum_output_bytes).saturating_sub(before);
                let nested_minimum = work.checked_sub(33).ok_or_else(|| ValueError::invariant("XML emitter Work quote is inconsistent"))?;
                let extra = remaining.saturating_sub(nested_minimum);
                let scan_budget = (extra / 2 + extra % 2).min(u64::try_from(available).unwrap_or(u64::MAX));
                let end = before.saturating_add(usize::try_from(scan_budget).unwrap_or(usize::MAX)).min(maximum_output_bytes);
                let turn: EscapeTurn = {
                    let mut nested = effect.nested_within(grant, remaining - scan_budget);
                    match self.phase {
                        Phase::Declaration => self.declaration.as_mut().unwrap().advance_vec(document, output, end, &mut nested),
                        Phase::Doctype => self.doctype.as_mut().unwrap().advance_vec(document, output, end, &mut nested),
                        Phase::Tree => self.tree.as_mut().unwrap().advance_vec(document, output, end, &mut nested),
                        _ => self.literal.advance_vec(output, end, &mut nested),
                    }
                }.map_err(|error| {
                    let mut progress = error.retained_progress();
                    let written = output.len().saturating_sub(before);
                    progress.copied_items = progress.copied_items.max(usize::from(written > 0));
                    progress.copied_bytes = progress.copied_bytes.max(written);
                    error.with_retained_progress(progress)
                })?.ok_or_else(|| ValueError::invariant("quoted XML document emission made no progress"))?;
                let scan = u64::try_from(turn.written).map_err(|_| ValueError::invariant("XML output Work overflow").with_retained_progress(turn.progress))?;
                if !effect.performed(32 + scan)? { return Err(ValueError::invariant("XML document state exceeded Work").with_retained_progress(turn.progress)); }
                if turn.written != 0 {
                    self.has_output = true;
                    for byte in &output[before..before + turn.written] { self.column = if *byte == b'\n' { 0 } else { self.column.checked_add(1).ok_or_else(|| ValueError::invariant("XML column overflow").with_retained_progress(turn.progress))? }; }
                }
                return Ok(Some(XmlWriteTurn { written: turn.written, progress: turn.progress }));
            }
            _ => {
                if !effect.performed(32)? { return Err(ValueError::invariant("XML document state exceeded Work")); }
                let metadata = self.metadata.ok_or_else(|| ValueError::invariant("XML document metadata disappeared"))?;
                self.phase = match self.phase {
                    Phase::Declaration => Phase::Prolog,
                    Phase::Prolog if !self.doctype_written && metadata.doctype_position == Some(self.prolog as u64) => { self.doctype = Some(DoctypeCursor::new(document)?); progress = RetainedCloneProgress { copied_items: 1, copied_bytes: DOCTYPE_METADATA_BYTES, ..Default::default() }; self.doctype_written = true; Phase::Doctype },
                    Phase::Prolog if self.prolog < metadata.prolog_len => Phase::PrologLookup,
                    Phase::Prolog => match metadata.root { Some(root) => { self.tree = Some(TreeCursor::new(root, self.column)); progress = RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * std::mem::size_of::<usize>(), ..Default::default() }; self.tree_return = TreeReturn::Root; Phase::Tree }, None => Phase::Epilog },
                    Phase::Doctype => { self.literal = LiteralCursor::new(b"\n"); Phase::NewlineDoctype },
                    Phase::NewlineDoctype => Phase::Prolog,
                    Phase::Tree => Phase::TreeClose,
                    Phase::TreeClose => { self.tree = None; match self.tree_return { TreeReturn::Prolog => { self.literal = LiteralCursor::new(b"\n"); Phase::NewlineProlog }, TreeReturn::Root => Phase::Epilog, TreeReturn::Epilog => { self.epilog += 1; Phase::Epilog } } },
                    Phase::NewlineProlog => { self.prolog += 1; Phase::Prolog },
                    Phase::Epilog if self.epilog < metadata.epilog_len && self.has_output => { self.literal = LiteralCursor::new(b"\n"); Phase::NewlineEpilog },
                    Phase::Epilog if self.epilog < metadata.epilog_len => Phase::EpilogLookup,
                    Phase::Epilog => Phase::Done,
                    Phase::NewlineEpilog => Phase::EpilogLookup,
                    _ => return Err(ValueError::invariant("XML document state is inconsistent")),
                };
            }
        }
        Ok(Some(XmlWriteTurn { written: 0, progress }))
    }
}

#[cfg(test)]
mod tests {
use super::XmlWriteCursor;
use crate::schema::snapshot::retained::RetainedXmlDocument;
use crate::standards::v1_0::subsets::base::io::text::snapshot::{xml_document_from_text, xml_document_to_text_checked};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{retained_clone::{RetainedCloneGrant, RetainedCloneStep}, retirement::{admit_owned_retirement, owned_retirement_birth_bytes}};

fn decode(hex: &str) -> String {
    let bytes: Vec<_> = hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
    String::from_utf8(bytes).unwrap()
}

#[test]
fn writer_resumes_the_canonical_document_at_every_byte_budget() {
    for row in include_str!("../🧪️fixtures/🔣️.tsv").lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let input = decode(fields[0]);
        let expected = decode(fields[1]);
        let source = xml_document_from_text(&input).unwrap();
        assert_eq!(xml_document_to_text_checked(&source).unwrap(), expected);
        let document = RetainedXmlDocument::try_from_document(&source).unwrap();
        for budget in 1..=16 {
            let mut cursor = XmlWriteCursor::new();
            let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
            let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d44), Generation(1), stock, || Some(1_000), 1_500, 10_000_000);
            let mut bytes = Vec::new();
            let mut saw_bulk = false;
            for _ in 0..1_000_000 {
                if cursor.is_done() { break; }
                let mut chunk = Vec::with_capacity(budget);
                caller.turn(stock, |cx| {
                    let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance_vec(&document, &mut chunk, budget, effect))?.expect("original effect");
                    cx.consume_retained(turn.unwrap().expect("funded document advance").progress)?;
                    Ok(())
                }).unwrap();
                saw_bulk |= chunk.len() > 1;
                bytes.extend_from_slice(&chunk);
            }
            assert!(cursor.is_done());
            assert_eq!(bytes, expected.as_bytes(), "budget {budget}");
            if budget == 16 && expected.len() > 16 { assert!(saw_bulk); }
            for _ in 0..100_000 {
                if cursor.terminal_is_empty() { break; }
                caller.retirement_turn(stock, |cx| {
                    let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.close_step(effect))?.expect("original effect");
                    cx.consume_retained(turn.unwrap().expect("funded cursor close"))?;
                    Ok(())
                }).unwrap();
            }
            assert!(cursor.terminal_is_empty());
            caller.retire(stock);
        }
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

#[test]
fn canceled_document_retires_a_live_tree_and_refuses_resume() {
    let row = include_str!("../🧪️fixtures/🔣️.tsv").lines().next().unwrap();
    let input = decode(row.split('\t').next().unwrap());
    let source = xml_document_from_text(&input).unwrap();
    let document = RetainedXmlDocument::try_from_document(&source).unwrap();
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x584d58), Generation(1), stock, || Some(1_000), 1_500, 1_000_000);
    let mut cursor = XmlWriteCursor::new();
    let mut bytes = Vec::new();
    for _ in 0..100_000 {
        if bytes.windows(5).any(|window| window == b"<path") { break; }
        let mut page = Vec::with_capacity(16);
        caller.turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.advance_vec(&document, &mut page, 16, effect))?.expect("original effect");
            cx.consume_retained(turn.unwrap().expect("funded document advance").progress)?;
            Ok(())
        }).unwrap();
        bytes.extend_from_slice(&page);
    }
    assert!(bytes.windows(5).any(|window| window == b"<path"));
    assert!(!cursor.terminal_is_empty());
    for _ in 0..100_000 {
        if cursor.terminal_is_empty() { break; }
        caller.retirement_turn(stock, |cx| {
            let (turn, _) = cx.with_original_effect(stock, |_, effect| cursor.close_step(effect))?.expect("original effect");
            cx.consume_retained(turn.unwrap().expect("funded cursor close"))?;
            Ok(())
        }).unwrap();
    }
    assert!(cursor.terminal_is_empty());
    assert!(cursor.next_demand(&document).is_err());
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
