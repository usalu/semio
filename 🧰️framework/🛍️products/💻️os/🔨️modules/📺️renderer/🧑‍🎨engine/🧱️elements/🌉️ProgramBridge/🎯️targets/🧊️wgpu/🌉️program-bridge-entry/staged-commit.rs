//! 🧾️ A paid borrowed view of the exact native staged commit publication.
use super::{NativeStagedBody, NativeStagedFrontier, NativeStagedPublicationReceipt};
use semio_framework::action_staging::{StagedFormLimits, StagedFormToken, STAGED_FORM_STATUS_EXTENSION, STAGED_COMMIT_INT, STAGED_COMMIT_UINT, STAGED_COMMIT_FLOAT, STAGED_COMMIT_LIST, parse_staged_commit_number};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, OriginalSourceTurnIdentity};
use ui_contract::{staged_form_status_metadata, ui_value_arena_registry, Component, UiCollectionHandle, UiDocumentLease, UiDocumentLeaseError, UiPageValue, UiText, UiValue, UiValueArena, UI_TEXT_MAX_BYTES, UI_VALUE_NONE};
use std::mem::size_of;

/// 🌱️ A borrowed fragment of a fully checked, unambiguous commit argument tree.
pub enum NativeStagedCommitPart<'a> {
    Map { key: Option<&'a str>, length: usize },
    List { key: Option<&'a str>, length: usize },
    Null { key: Option<&'a str> },
    Bool { key: Option<&'a str>, value: bool },
    Int { key: Option<&'a str>, value: i64 },
    UInt { key: Option<&'a str>, value: u64 },
    Float { key: Option<&'a str>, value: f64 },
    Text { key: Option<&'a str>, value: &'a str },
    End,
}

/// 👣️ One paid step either waits, emits a fragment or finishes the borrowed projection.
pub enum NativeStagedCommitStep { Pending, Advanced(RetainedCloneProgress), Emitted(RetainedCloneProgress), Complete }

/// 📦️ An inline owned fragment, retained between the authenticated cursor and a paid consumer.
#[derive(semio_framework_value::RetireOwned)]
pub enum NativeStagedOwnedFragment {
    Map { key: Option<UiText>, length: usize }, List { key: Option<UiText>, length: usize },
    Null { key: Option<UiText> }, Bool { key: Option<UiText>, value: bool },
    Int { key: Option<UiText>, value: i64 }, UInt { key: Option<UiText>, value: u64 },
    Float { key: Option<UiText>, value: f64 }, Text { key: Option<UiText>, value: UiText }, End,
}
impl NativeStagedOwnedFragment {
    fn capture(part: NativeStagedCommitPart<'_>) -> Result<Self, ValueError> {
        let copy = |text: &str| UiText::try_from_str(text).ok_or_else(|| invalid("staging.commit-fragment-text"));
        let key = |value: Option<&str>| value.map(copy).transpose();
        Ok(match part {
            NativeStagedCommitPart::Map { key: k, length } => Self::Map { key: key(k)?, length },
            NativeStagedCommitPart::List { key: k, length } => Self::List { key: key(k)?, length },
            NativeStagedCommitPart::Null { key: k } => Self::Null { key: key(k)? },
            NativeStagedCommitPart::Bool { key: k, value } => Self::Bool { key: key(k)?, value },
            NativeStagedCommitPart::Int { key: k, value } => Self::Int { key: key(k)?, value },
            NativeStagedCommitPart::UInt { key: k, value } => Self::UInt { key: key(k)?, value },
            NativeStagedCommitPart::Float { key: k, value } => Self::Float { key: key(k)?, value },
            NativeStagedCommitPart::Text { key: k, value } => Self::Text { key: key(k)?, value: copy(value)? },
            NativeStagedCommitPart::End => Self::End,
        })
    }
}

/// 🤲️ Holds at most one fragment under the original Source dispatch until paid transfer.
pub struct NativeStagedFragmentHandoff { source_turn: OriginalSourceTurnIdentity, fragment: Option<NativeStagedOwnedFragment>, closed: bool }
impl NativeStagedFragmentHandoff {
    pub fn demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() } }
    pub fn admit(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
        if output.is_some() { return Err(invalid("staging.fragment-output")); }
        let source_turn = source(effect)?;
        let demand = Self::demand();
        if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(false); }
        *output = Some(Self { source_turn, fragment: None, closed: false });
        Ok(true)
    }
    pub fn advance(&mut self, cursor: &mut NativeStagedCommitCursor, document: &UiDocumentLease, publication: &NativeStagedPublicationReceipt, surface: &str, issued: &StagedFormToken, frontier: &NativeStagedFrontier<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<NativeStagedCommitStep, ValueError> {
        require_source(self.source_turn, effect)?;
        if self.closed { return Err(invalid("staging.fragment-closed")); }
        if self.fragment.is_some() { return Ok(NativeStagedCommitStep::Pending); }
        cursor.advance_with_capture(document, publication, surface, issued, frontier, effect, size_of::<NativeStagedOwnedFragment>(), (UI_TEXT_MAX_BYTES as u64) * 2 + 1, |part| {
            self.fragment = Some(NativeStagedOwnedFragment::capture(part)?);
            Ok(())
        })
    }
    pub(super) fn fragment_ready(&self) -> bool { self.fragment.is_some() }
    pub(super) fn closed(&self) -> bool { self.closed }
    pub fn take(&mut self, output: &mut Option<NativeStagedOwnedFragment>, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
        require_source(self.source_turn, effect)?;
        if self.closed { return Err(invalid("staging.fragment-closed")); }
        if output.is_some() { return Err(invalid("staging.fragment-output")); }
        if self.fragment.is_none() { return Ok(false); }
        let demand = RetirementDemand { copy_bytes: size_of::<NativeStagedOwnedFragment>(), depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(false); }
        *output = self.fragment.take();
        Ok(true)
    }
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
        require_source(self.source_turn, effect)?;
        if self.closed { return Ok(true); }
        if !effect.funds(Self::demand(), 1)? || !effect.performed(1)? { return Ok(false); }
        self.fragment = None;
        self.closed = true;
        Ok(true)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Frame { handle: Option<UiCollectionHandle>, next: usize, remaining: usize, length: usize, map: bool }

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }
fn source(effect: &RetainedAllocationEffect<'_>) -> Result<OriginalSourceTurnIdentity, ValueError> {
    effect.work_source_turn().ok_or_else(|| invalid("staging.commit-source"))
}
fn require_source(expected: OriginalSourceTurnIdentity, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
    if source(effect)? != expected { return Err(invalid("staging.commit-owner")); }
    Ok(())
}
fn text(value: &UiValue) -> Option<&str> { if let UiValue::Text(value) = value { Some(value.as_str()) } else { None } }
fn escaped(value: &str) -> usize { value.chars().map(|c| match c { '"' | '\\' | '\u{8}' | '\t' | '\n' | '\u{c}' | '\r' => 2, c if (c as u32) < 32 => 6, c => c.len_utf8() }).sum() }
fn make_frame(arena: &UiValueArena, handle: Option<UiCollectionHandle>, length: usize, map: bool) -> Result<Frame, ValueError> {
    if length == 0 {
        if let Some(handle) = handle { if arena.borrowed_collection(handle) != Some((UI_VALUE_NONE, 0)) { return Err(invalid("staging.commit-collection")); } }
        return Ok(Frame { handle, next: UI_VALUE_NONE, remaining: 0, length, map });
    }
    let handle = handle.ok_or_else(|| invalid("staging.commit-collection"))?;
    let (next, count) = arena.borrowed_collection(handle).ok_or_else(|| invalid("staging.commit-collection"))?;
    if count != length || next == UI_VALUE_NONE { return Err(invalid("staging.commit-collection")); }
    Ok(Frame { handle: Some(handle), next, remaining: length, length, map })
}
#[derive(Clone, Copy)]
enum TaggedValue { List(Frame), Number(semio_framework_value::Number) }

fn tagged_value(arena: &UiValueArena, value: &UiValue) -> Result<TaggedValue, ValueError> {
    let UiValue::List(pair) = value else { return Err(invalid("staging.commit-tag")); };
    if pair.len() != 2 { return Err(invalid("staging.commit-tag")); }
    let pair_frame = make_frame(arena, pair.handle, pair.len(), false)?;
    let handle = pair_frame.handle.ok_or_else(|| invalid("staging.commit-tag"))?;
    let (second, first) = arena.borrowed_page(handle, pair_frame.next).ok_or_else(|| invalid("staging.commit-tag"))?;
    let UiPageValue::List(UiValue::Text(tag)) = first else { return Err(invalid("staging.commit-tag")); };
    let (end, payload) = arena.borrowed_page(handle, second).ok_or_else(|| invalid("staging.commit-tag"))?;
    if end != UI_VALUE_NONE { return Err(invalid("staging.commit-tag")); }
    if tag.as_str() == STAGED_COMMIT_LIST {
        let UiPageValue::List(UiValue::List(items)) = payload else { return Err(invalid("staging.commit-tag")); };
        if items.handle == Some(handle) { return Err(invalid("staging.commit-cycle")); }
        return Ok(TaggedValue::List(make_frame(arena, items.handle, items.len(), false)?));
    }
    let UiPageValue::List(UiValue::Text(payload)) = payload else { return Err(invalid("staging.commit-tag")); };
    if !matches!(tag.as_str(), STAGED_COMMIT_INT | STAGED_COMMIT_UINT | STAGED_COMMIT_FLOAT) { return Err(invalid("staging.commit-tag")); }
    parse_staged_commit_number(tag.as_str(), payload.as_str()).map(TaggedValue::Number).ok_or_else(|| invalid("staging.commit-number"))
}

fn decode_value<'a>(arena: &UiValueArena, value: &'a UiValue, key: Option<&'a str>) -> Result<(NativeStagedCommitPart<'a>, Option<Frame>, usize), ValueError> {
    Ok(match value {
            UiValue::Null => (NativeStagedCommitPart::Null { key }, None, 4),
            UiValue::Bool(value) => (NativeStagedCommitPart::Bool { key, value: *value }, None, if *value { 4 } else { 5 }),
            UiValue::Number(_) => return Err(invalid("staging.commit-raw-number")),
            UiValue::Text(value) => (NativeStagedCommitPart::Text { key, value: value.as_str() }, None, escaped(value.as_str()) + 2),
            UiValue::Map(map) => {
                let child = make_frame(arena, map.handle, map.len(), true)?;
                (NativeStagedCommitPart::Map { key, length: map.len() }, Some(child), 2)
            }
            UiValue::List(_) => match tagged_value(arena, value)? {
                TaggedValue::List(child) => (NativeStagedCommitPart::List { key, length: child.length }, Some(child), 2),
                TaggedValue::Number(semio_framework_value::Number::Int(value)) => (NativeStagedCommitPart::Int { key, value }, None, 32),
                TaggedValue::Number(semio_framework_value::Number::UInt(value)) => (NativeStagedCommitPart::UInt { key, value }, None, 32),
                TaggedValue::Number(semio_framework_value::Number::Float(value)) => (NativeStagedCommitPart::Float { key, value }, None, 32),
            },
    })
}

/// 🧷️ Retains only fixed cursor state; the caller retains the original document lease and frontier.
pub struct NativeStagedCommitCursor {
    source_turn: OriginalSourceTurnIdentity,
    body: NativeStagedBody,
    action: UiText, generation: UiText, revision: UiText, window: UiText,
    ordinal: usize, root_ordinal: Option<usize>, status_ordinal: Option<usize>, status_count: usize,
    args: Option<Frame>, stack: [Option<Frame>; 64], depth: usize, seen: usize, bytes: usize,
    phase: u8, root_opened: bool, closing: bool,
}
impl NativeStagedCommitCursor {
    /// 📏️ Quotes the fixed source identity, token and traversal state.
    pub fn admission_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() } }
    /// 📥️ Captures the exact issued token and Source dispatch without cloning the retained lease.
    pub fn admit(document: &UiDocumentLease, publication: &NativeStagedPublicationReceipt, issued: &StagedFormToken, frontier: &NativeStagedFrontier<'_>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let body = publication.body();
        if !publication.covers(document, issued, frontier) || output.is_some() || !body.ready || document.root_identity() != Some(body.owner) || !frontier.owns_token(issued) { return Err(invalid("staging.commit-owner")); }
        if [&issued.action, &issued.generation, &issued.revision, &issued.window].iter().any(|value| value.len() > UI_TEXT_MAX_BYTES) { return Err(invalid("staging.commit-token")); }
        let source_turn = source(effect)?;
        let demand = Self::admission_demand();
        let work = 1u64 + (issued.action.len() + issued.generation.len() + issued.revision.len() + issued.window.len()) as u64;
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(None); }
        let fixed = |value: &str| UiText::try_from_str(value).ok_or_else(|| invalid("staging.commit-token"));
        *output = Some(Self { source_turn, body, action: fixed(&issued.action)?, generation: fixed(&issued.generation)?, revision: fixed(&issued.revision)?, window: fixed(&issued.window)?, ordinal: 0, root_ordinal: None, status_ordinal: None, status_count: 0, args: None, stack: [None; 64], depth: 0, seen: 0, bytes: 0, phase: 0, root_opened: false, closing: false });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    pub(super) fn fresh(&self, effect: &RetainedAllocationEffect<'_>) -> Result<bool, ValueError> { require_source(self.source_turn, effect)?; Ok(!self.closing && self.phase == 0 && self.ordinal == 0) }
    pub(super) fn complete(&self) -> bool { !self.closing && self.phase == 3 }
    pub(super) fn closed(&self) -> bool { self.closing }
    fn token_matches(&self, token: &StagedFormToken) -> bool {
        self.action.as_str() == token.action && self.generation.as_str() == token.generation && self.revision.as_str() == token.revision && self.window.as_str() == token.window
    }
    /// 📏️ Quotes one bounded node/page step and its identity checks.
    pub fn demand(&self) -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Frame>() * 2 + size_of::<usize>() * 4, depth: 1, ..Default::default() } }
    /// 👣️ Revalidates the live frontier and lease before every bounded page or fragment.
    /// The callback holds both arena read guards and must consume borrowed fragments without re-entering either arena.
    pub fn advance(&mut self, document: &UiDocumentLease, publication: &NativeStagedPublicationReceipt, surface: &str, issued: &StagedFormToken, frontier: &NativeStagedFrontier<'_>, effect: &mut RetainedAllocationEffect<'_>, emit: impl FnMut(NativeStagedCommitPart<'_>) -> Result<(), ValueError>) -> Result<NativeStagedCommitStep, ValueError> {
        self.advance_with_capture(document, publication, surface, issued, frontier, effect, 0, 0, emit)
    }
    fn advance_with_capture(&mut self, document: &UiDocumentLease, publication: &NativeStagedPublicationReceipt, surface: &str, issued: &StagedFormToken, frontier: &NativeStagedFrontier<'_>, effect: &mut RetainedAllocationEffect<'_>, capture_copy: usize, capture_work: u64, mut emit: impl FnMut(NativeStagedCommitPart<'_>) -> Result<(), ValueError>) -> Result<NativeStagedCommitStep, ValueError> {
        if self.closing { return Err(invalid("staging.commit-closed")); }
        require_source(self.source_turn, effect)?;
        if [&issued.action, &issued.generation, &issued.revision, &issued.window].iter().any(|value| value.len() > UI_TEXT_MAX_BYTES) { return Err(invalid("staging.commit-token")); }
        if !publication.covers(document, issued, frontier) || publication.body() != self.body || !self.token_matches(issued) || !frontier.owns_token(issued) || document.root_identity() != Some(self.body.owner) { return Err(invalid("staging.commit-owner")); }
        let read = match document.try_read() { Ok(read) => read, Err(UiDocumentLeaseError::Contended) => return Ok(NativeStagedCommitStep::Pending), Err(_) => return Err(invalid("staging.commit-lease")) };
        let header = read.header().map_err(|_| invalid("staging.commit-lease"))?;
        if header.surface.as_ref() != surface || header.generation != self.body.generation || header.revision != self.body.revision || header.root != self.body.root || read.len() != header.node_count { return Err(invalid("staging.commit-lease")); }
        let arena = if self.phase != 0 || self.ordinal == read.len() {
            match ui_value_arena_registry().borrow() { Ok(Some(arena)) => Some(arena), Ok(None) => return Ok(NativeStagedCommitStep::Pending), Err(_) => return Err(invalid("staging.commit-arena")) }
        } else { None };
        let root_children = self.root_ordinal.and_then(|index| read.exact_node(index, self.body.root).ok()).map_or(0, |root| root.children.len());
        let page_bytes = if self.root_opened && self.depth > 0 {
            let frame = self.stack[self.depth - 1].ok_or_else(|| invalid("staging.commit-stack"))?;
            if frame.remaining > 0 {
                let arena = arena.as_ref().ok_or_else(|| invalid("staging.commit-arena"))?;
                let (_, page) = arena.borrowed_page(frame.handle.ok_or_else(|| invalid("staging.commit-collection"))?, frame.next).ok_or_else(|| invalid("staging.commit-collection"))?;
                match page { UiPageValue::Map(key, value) => key.as_str().len() + if matches!(value, UiValue::List(_)) { UI_TEXT_MAX_BYTES * 2 } else { text(value).map_or(0, str::len) }, UiPageValue::List(value) => if matches!(value, UiValue::List(_)) { UI_TEXT_MAX_BYTES * 2 } else { text(value).map_or(0, str::len) } }
            } else { 0 }
        } else { 0 };
        let token_bytes = issued.action.len() + issued.generation.len() + issued.revision.len() + issued.window.len();
        let extra_work = if self.phase == 2 { capture_work } else { 0 };
        let work = 8192u64.checked_add((root_children + token_bytes + page_bytes) as u64).and_then(|work| work.checked_add(extra_work)).ok_or_else(|| invalid("staging.commit-work"))?;
        let mut demand = self.demand();
        if self.phase == 2 { demand.copy_bytes = demand.copy_bytes.checked_add(capture_copy).ok_or_else(|| invalid("staging.fragment-capacity"))?; }
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(NativeStagedCommitStep::Pending); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if self.phase == 0 && self.ordinal < read.len() {
            let node = read.node_at(self.ordinal).ok_or_else(|| invalid("staging.commit-body"))?;
            if node.id == self.body.root && self.root_ordinal.replace(self.ordinal).is_some() { return Err(invalid("staging.commit-body")); }
            if let Component::Extension(extension) = &node.component {
                if extension.extension.as_str() == STAGED_FORM_STATUS_EXTENSION {
                    self.status_count += 1;
                    if node.id == self.body.status { self.status_ordinal = Some(self.ordinal); }
                }
            }
            self.ordinal += 1;
            return Ok(NativeStagedCommitStep::Advanced(progress));
        }
        let root = read.exact_node(self.root_ordinal.ok_or_else(|| invalid("staging.commit-body"))?, self.body.root).map_err(|_| invalid("staging.commit-body"))?;
        let row = read.exact_node(self.status_ordinal.ok_or_else(|| invalid("staging.commit-body"))?, self.body.status).map_err(|_| invalid("staging.commit-body"))?;
        if self.status_count != 1 { return Err(invalid("staging.commit-status")); }
        let metadata = staged_form_status_metadata(root, row).ok_or_else(|| invalid("staging.commit-status"))?;
        let arena = arena.as_ref().ok_or_else(|| invalid("staging.commit-arena"))?;
        let args = super::staged_body::status_arguments(&arena, metadata, issued, false)
            .flatten().ok_or_else(|| invalid("staging.commit-status"))?;
        let UiValue::Map(map) = args else { return Err(invalid("staging.commit-args")); };
        let args = make_frame(&arena, map.handle, map.len(), true)?;
        if self.phase == 0 { self.args = Some(args); self.phase = 1; return Ok(NativeStagedCommitStep::Advanced(progress)); }
        if self.args != Some(args) { return Err(invalid("staging.commit-args")); }
        if self.phase == 3 { return Ok(NativeStagedCommitStep::Complete); }
        if !self.root_opened {
            if self.phase == 2 { emit(NativeStagedCommitPart::Map { key: None, length: args.remaining })?; }
            self.stack[0] = Some(args); self.depth = 1; self.root_opened = true; self.bytes = 2;
            return Ok(if self.phase == 2 { NativeStagedCommitStep::Emitted(progress) } else { NativeStagedCommitStep::Advanced(progress) });
        }
        let frame = self.stack[self.depth - 1].ok_or_else(|| invalid("staging.commit-stack"))?;
        if frame.remaining == 0 {
            if frame.next != UI_VALUE_NONE { return Err(invalid("staging.commit-collection")); }
            let emitting = self.phase == 2;
            if emitting { emit(NativeStagedCommitPart::End)?; }
            self.stack[self.depth - 1] = None; self.depth -= 1;
            if self.depth == 0 { if self.phase == 1 { self.phase = 2; self.root_opened = false; self.seen = 0; } else { self.phase = 3; } }
            return Ok(if emitting { NativeStagedCommitStep::Emitted(progress) } else { NativeStagedCommitStep::Advanced(progress) });
        }
        let (next, page) = arena.borrowed_page(frame.handle.ok_or_else(|| invalid("staging.commit-collection"))?, frame.next).ok_or_else(|| invalid("staging.commit-collection"))?;
        let (key, value) = match (frame.map, page) { (true, UiPageValue::Map(key, value)) => (Some(key.as_str()), value), (false, UiPageValue::List(value)) => (None, value), _ => return Err(invalid("staging.commit-collection")) };
        if let UiValue::List(pair) = value {
            if pair.handle.is_some() && self.stack[..self.depth].iter().flatten().any(|frame| frame.handle == pair.handle) {
                return Err(invalid("staging.commit-cycle"));
            }
        }
        let (item, child, value_bytes) = decode_value(&arena, value, key)?;
        let bytes = usize::from(frame.remaining < frame.length) + key.map_or(0, |key| escaped(key) + 3) + value_bytes;
        let next_bytes = self.bytes.checked_add(bytes).ok_or_else(|| invalid("staging.commit-capacity"))?;
        if next_bytes > StagedFormLimits::FRAMEWORK.utf8_bytes { return Err(invalid("staging.commit-capacity")); }
        if self.seen >= StagedFormLimits::FRAMEWORK.nodes || child.is_some() && self.depth == self.stack.len() { return Err(invalid("staging.commit-capacity")); }
        if let Some(child) = child { if child.handle.is_some() && self.stack[..self.depth].iter().flatten().any(|frame| frame.handle == child.handle) { return Err(invalid("staging.commit-cycle")); } }
        if self.phase == 2 { emit(item)?; }
        let parent = self.stack[self.depth - 1].as_mut().expect("frame was read above"); parent.next = next; parent.remaining -= 1; self.seen += 1; self.bytes = next_bytes;
        if let Some(child) = child { self.stack[self.depth] = Some(child); self.depth += 1; }
        Ok(if self.phase == 2 { NativeStagedCommitStep::Emitted(progress) } else { NativeStagedCommitStep::Advanced(progress) })
    }
    /// 🛑️ Retires only inline traversal state; the caller retains the exact lease.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
        if self.closing { return Ok(true); }
        require_source(self.source_turn, effect)?;
        let demand = RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(false); }
        self.stack = [None; 64]; self.depth = 0; self.closing = true; Ok(true)
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn normalized(arena: &UiValueArena, value: &UiValue) -> Result<Value, ValueError> {
        let (part, child, _) = decode_value(arena, value, None)?;
        Ok(match part {
            NativeStagedCommitPart::Null { .. } => json!({"null":true}),
            NativeStagedCommitPart::Bool { value, .. } => json!({"bool":value}),
            NativeStagedCommitPart::Int { value, .. } => json!({"int":value.to_string()}),
            NativeStagedCommitPart::UInt { value, .. } => json!({"uint":value.to_string()}),
            NativeStagedCommitPart::Float { value, .. } => json!({"float":format!("{:016x}", value.to_bits())}),
            NativeStagedCommitPart::Text { value, .. } => json!({"text":value}),
            NativeStagedCommitPart::Map { .. } | NativeStagedCommitPart::List { .. } => {
                let frame = child.ok_or_else(|| invalid("test.frame"))?;
                let mut next = frame.next;
                let mut list = Vec::new();
                let mut map = serde_json::Map::new();
                for _ in 0..frame.length {
                    let handle = frame.handle.ok_or_else(|| invalid("test.frame"))?;
                    let (following, page) = arena.borrowed_page(handle, next).ok_or_else(|| invalid("test.page"))?;
                    match (frame.map, page) {
                        (true, UiPageValue::Map(key, value)) => { map.insert(key.as_str().to_owned(), normalized(arena, value)?); }
                        (false, UiPageValue::List(value)) => list.push(normalized(arena, value)?),
                        _ => return Err(invalid("test.page")),
                    }
                    next = following;
                }
                if next != UI_VALUE_NONE { return Err(invalid("test.page")); }
                if frame.map { json!({"map":map}) } else { json!({"list":list}) }
            }
            NativeStagedCommitPart::End => return Err(invalid("test.end")),
        })
    }

    #[test]
    fn typed_commit_fixture_preserves_numeric_variants_bits_and_lists() {
        let _arena = ui_contract::testkit::UiArenaFixture::new();
        let rows: Value = serde_json::from_str(include_str!("staged-commit-cases.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let value: UiValue = serde_json::from_value(row["encoded"].clone()).unwrap();
            let actual = {
                let guard = ui_value_arena_registry().borrow().unwrap();
                let arena = guard.as_ref().expect("test arena");
                normalized(arena, &value).ok()
            };
            let expected = if row["want"].is_null() { None } else { Some(row["want"].clone()) };
            assert_eq!(actual, expected, "{}", row["id"]);
        }
    }

    struct SourceWork(OriginalSourceTurnIdentity);
    impl semio_framework_value::retained_clone::OriginalWorkRecipient for SourceWork {
        type Context<'turn, 'source> = ();
        fn validate_context<'turn, 'source>(&self, _: &()) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
        fn source_turn<'turn, 'source>(&self, _: &()) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { Some(self.0) }
        fn admits<'reply, 'turn, 'source>(&mut self, _: &mut (), quote: semio_framework_value::retained_clone::OriginalWorkQuote<'reply>, _: u64, _: u64) -> semio_framework_value::retained_clone::OriginalWorkQuoteComplete<'reply> where 'source: 'turn { quote.complete(Ok(true)) }
        fn settle_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: semio_framework_value::retained_clone::OriginalWorkPartialCheck<'reply>) -> semio_framework_value::retained_clone::OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
        fn recover_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: semio_framework_value::retained_clone::OriginalWorkPartialCheck<'reply>) -> semio_framework_value::retained_clone::OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.pending() }
    }

    fn source_turn<R>(identity: OriginalSourceTurnIdentity, run: impl FnOnce(&RetainedAllocationEffect<'_>) -> R) -> R {
        use semio_framework_value::retained_clone::{OriginalWork, OriginalWorkAuthority};
        let mut authority = OriginalWorkAuthority::new(SourceWork(identity));
        authority.with_loan(&mut (), |loan| {
            let mut loan = loan.reborrow();
            let mut work = OriginalWork::empty();
            work.recipient = Some(&mut loan);
            let (mut action, mut receipt, mut actual) = (None, None, None);
            assert_eq!(work.prepare_for_action(1, &mut action).unwrap(), Some(true));
            work.issue_performed_for_action(action, &mut receipt).unwrap();
            let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
            let result = { let effect = RetainedAllocationEffect::new(grant, 1, &mut actual, receipt.as_mut().unwrap()); run(&effect) };
            work.claim_performed_for_action(action, &mut receipt).unwrap();
            work.cancel_for_action(&mut action).unwrap();
            result
        }).unwrap()
    }

    #[test]
    fn cursor_source_rejects_successor_dispatch_from_same_issuer() {
        use semio_framework_value::retained_clone::OriginalSourceTurnIssuer;
        let issuer = OriginalSourceTurnIssuer::new();
        let original = issuer.issue().unwrap();
        let successor = issuer.issue().unwrap();
        let other = OriginalSourceTurnIssuer::new().issue().unwrap();
        let rows: Value = serde_json::from_str(include_str!("staged-commit-source.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let identity = match row["id"].as_str().unwrap() {
                "original" => original.identity(),
                "successor" => successor.identity(),
                "foreign" => other.identity(),
                _ => panic!("invalid Source fixture"),
            };
            assert_eq!(source_turn(identity, |effect| require_source(original.identity(), effect)).is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["id"]);
        }
    }

    fn handoff_turn<R>(identity: OriginalSourceTurnIdentity, bytes: usize, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> R {
        use semio_framework_value::retained_clone::{OriginalWork, OriginalWorkAuthority};
        let mut authority = OriginalWorkAuthority::new(SourceWork(identity));
        authority.with_loan(&mut (), |loan| {
            let mut loan = loan.reborrow();
            let mut work = OriginalWork::empty();
            work.recipient = Some(&mut loan);
            let (mut action, mut receipt, mut actual) = (None, None, None);
            assert_eq!(work.prepare_for_action(8, &mut action).unwrap(), Some(true));
            work.issue_performed_for_action(action, &mut receipt).unwrap();
            let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: bytes, maximum_capacity_bytes: bytes, maximum_release_bytes: bytes, maximum_depth: 64 };
            let result = { let mut effect = RetainedAllocationEffect::new(grant, 8, &mut actual, receipt.as_mut().unwrap()); run(&mut effect) };
            work.claim_performed_for_action(action, &mut receipt).unwrap();
            work.cancel_for_action(&mut action).unwrap();
            result
        }).unwrap()
    }

    #[test]
    fn funded_fragment_handoff_retains_on_refusal_and_rejects_successor() {
        use semio_framework_value::retained_clone::OriginalSourceTurnIssuer;
        let issuer = OriginalSourceTurnIssuer::new();
        let original = issuer.issue().unwrap();
        let successor = issuer.issue().unwrap();
        let mut owner = None;
        assert!(!handoff_turn(original.identity(), 0, |effect| NativeStagedFragmentHandoff::admit(&mut owner, effect)).unwrap());
        assert!(owner.is_none());
        assert!(handoff_turn(original.identity(), 8192, |effect| NativeStagedFragmentHandoff::admit(&mut owner, effect)).unwrap());
        let owner = owner.as_mut().unwrap();
        owner.fragment = Some(NativeStagedOwnedFragment::capture(NativeStagedCommitPart::Float { key: Some("value"), value: -0.0 }).unwrap());
        let rows: Value = serde_json::from_str(include_str!("staged-handoff.json")).unwrap();
        assert_eq!(rows[0]["outcome"], "pending");
        assert_eq!(rows[1]["outcome"], "refused");
        assert_eq!(rows[2]["outcome"], "transferred");
        assert_eq!(rows[3]["outcome"], "pending");
        let mut output = None;
        assert!(!handoff_turn(original.identity(), 0, |effect| owner.take(&mut output, effect)).unwrap());
        assert!(output.is_none());
        assert!(handoff_turn(successor.identity(), 8192, |effect| owner.take(&mut output, effect)).is_err());
        assert!(output.is_none());
        assert!(handoff_turn(original.identity(), 8192, |effect| owner.take(&mut output, effect)).unwrap());
        match output.take().unwrap() {
            NativeStagedOwnedFragment::Float { key: Some(key), value } => { assert_eq!(key.as_str(), "value"); assert_eq!(value.to_bits(), (-0.0f64).to_bits()); },
            _ => panic!("wrong fragment"),
        }
        assert!(!handoff_turn(original.identity(), 8192, |effect| owner.take(&mut output, effect)).unwrap());
        assert!(handoff_turn(original.identity(), 8192, |effect| owner.close(effect)).unwrap());
        assert!(handoff_turn(original.identity(), 8192, |effect| owner.take(&mut output, effect)).is_err());
    }

}
