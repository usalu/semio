//! 📡️ Typed original text reply for the retained extension wire.
#[path = "📥️parse/🦀️.rs"]
mod parse;
pub use parse::TextJsonRead;
#[path = "📥️request/🦀️.rs"]
mod request;
pub use request::{TextRequestFailure, TextRequestRead};
#[path = "🖼️source/🦀️.rs"]
mod source;
pub use source::TextSceneSourceRead;
#[path = "🧵️invoke/🦀️.rs"]
mod invoke;
pub use invoke::{TextInvocation, TextInvocationFailure};
#[path = "🛑️cancel/🦀️.rs"]
mod cancel;
pub use cancel::TextCancellation;
#[path = "📤️contiguous/🦀️.rs"]
mod contiguous;
pub use contiguous::WireMaterialize;
#[path = "🧑️owner/🦀️.rs"]
mod owner;
pub use owner::TextExtensionResources;
use flow_extension_sdk::{DrawingTextDecimal, DrawingTextTransferOutput, LineCap, LineJoin, StrokeDash};
use semio_framework_job::{OriginalDomainProjection, OriginalDomainView as View};
use semio_framework_pack_json::{ArtifactCanonicalJsonTree as Tree, ArtifactCanonicalJsonNode as Node, ArtifactCanonicalJsonText as Text};
use semio_framework_value::{ValueError, ValueRefusalKind, RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_framework_value::retirement::allocation_return::original::SharedOriginalStorage;

/// 🎟️ Binds one retained producer to the original request allocation and job epoch.
#[derive(Clone, Copy)]
pub struct TextInvocationIdentity { operation: u64, generation: u64, source: usize, length: usize }
semio_framework_value::artifact_retire_leaf!(TextInvocationIdentity);
impl TextInvocationIdentity {
    pub fn new(source: &[u8], cx: &semio_framework_job::StepContext<'_>) -> Self { Self { operation: cx.operation().0, generation: cx.generation().0, source: source.as_ptr() as usize, length: source.len() } }
    pub fn matches(&self, source: &[u8], cx: &semio_framework_job::StepContext<'_>) -> bool { self.operation == cx.operation().0 && self.generation == cx.generation().0 && self.source == source.as_ptr() as usize && self.length == source.len() }
}

fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "text reply projection ordinal is absent") }

#[derive(Default, semio_framework_value::RetireOwned)]
pub struct TextBinding {
    pub cancellation_id: String,
    pub generation: String,
    pub handle: String,
    pub revision: String,
    pub window_id: String,
    pub window_kind_id: String,
}

impl TextBinding {
    pub fn key_demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<[u8; 64]>>(), depth: 1, ..Default::default() } }
    pub const fn key_work_demand() -> u64 { 64 }
    pub fn key_into(&self, output: &mut Option<[u8; 64]>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if output.is_some() || self.handle.len() != 64 { return Err(invalid()); }
            let demand = Self::key_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < Self::key_work_demand() { return Ok(None); }
            if !effect.performed(Self::key_work_demand())? { return Err(invalid()); }
            let mut key = [0; 64]; key.copy_from_slice(self.handle.as_bytes()); *output = Some(key);
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text handle key receipt") }
    }
}

/// 🪪️ Compares cancellation authority one byte at a time without copying either binding.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct TextBindingMatch { field: usize, position: usize, result: Option<bool> }
impl TextBindingMatch {
    pub fn demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + 2, depth: 1, ..Default::default() } }
    pub const fn work_demand() -> u64 { 1 }
    pub fn result(&self) -> Option<bool> { self.result }
    pub fn step(&mut self, original: &TextBinding, candidate: &TextBinding, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress> {
        let before = effect.performed_boundary();
        let result = (|| {
            if self.result.is_some() { return Err(invalid()); }
            let demand = Self::demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < Self::work_demand() { return Ok(Default::default()); }
            if !effect.performed(Self::work_demand())? { return Err(invalid()); }
            fn fields(binding: &TextBinding) -> [&str; 6] { [binding.cancellation_id.as_str(), binding.generation.as_str(), binding.handle.as_str(), binding.revision.as_str(), binding.window_id.as_str(), binding.window_kind_id.as_str()] }
            let original = fields(original); let candidate = fields(candidate);
            if self.field == original.len() { self.result = Some(true); }
            else if original[self.field].len() != candidate[self.field].len() { self.result = Some(false); }
            else if self.position == original[self.field].len() { self.field += 1; self.position = 0; }
            else { if original[self.field].as_bytes()[self.position] != candidate[self.field].as_bytes()[self.position] { self.result = Some(false); } self.position += 1; }
            Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text binding match receipt") }
    }
}

/// 🧭️ Incrementally selects each request member and moves its original value to the binding.
#[derive(semio_framework_value::RetireOwned)]
pub struct TextBindingDecode { binding: Option<TextBinding>, required: u8, candidate: usize, position: usize, value_position: usize, cancel: bool, complete: bool }
impl TextBindingDecode {
    pub fn new(cancel: bool) -> Self { Self { binding: Some(TextBinding::default()), required: 0, candidate: 0, position: 0, value_position: 0, cancel, complete: false } }
    pub fn complete(&self) -> bool { self.complete }
    pub fn demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<(String, semio_framework_pack_json::Value)>>() + std::mem::size_of::<Option<TextBinding>>() + 2 * std::mem::size_of::<usize>(), depth: 1, ..Default::default() } }
    pub const fn work_demand() -> u64 { 128 }
    pub fn step(&mut self, root: &mut semio_framework_pack_json::Value, member: &mut Option<(String, semio_framework_pack_json::Value)>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress> {
        let before = effect.performed_boundary();
        let result = (|| {
            if self.complete || member.is_some() { return Err(invalid()); }
            let demand = Self::demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < Self::work_demand() { return Ok(Default::default()); }
            if !effect.performed(Self::work_demand())? { return Err(invalid()); }
            let semio_framework_pack_json::Value::Object(object) = root else { return Err(invalid()); };
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            if object.is_empty() { if self.required != 127 { return Err(invalid()); } self.complete = true; return Ok(progress); }
            let names = ["cancellationId", "generation", "handle", "kind", "revision", "windowId", "windowKindId"];
            let (name, value) = object.last_member().ok_or_else(invalid)?;
            let expected = names.get(self.candidate).ok_or_else(invalid)?;
            if name.len() != expected.len() { self.candidate += 1; self.position = 0; return Ok(progress); }
            if self.position < name.len() { let equal = name.as_bytes()[self.position] == expected.as_bytes()[self.position]; self.position += 1; if !equal { self.candidate += 1; self.position = 0; } return Ok(progress); }
            let bit = 1u8 << self.candidate;
            if self.required & bit != 0 { return Err(invalid()); }
            let semio_framework_pack_json::Value::String(value) = value else { return Err(invalid()); };
            if matches!(self.candidate, 0 | 1) {
                if value.is_empty() || (value.len() > 1 && value.starts_with('0')) { return Err(invalid()); }
                if self.value_position < value.len() {
                    if !value.as_bytes()[self.value_position].is_ascii_digit() { return Err(invalid()); }
                    self.value_position += 1;
                    return Ok(progress);
                }
            }
            let valid = match self.candidate {
                5 | 6 => !value.is_empty(),
                0 | 1 => true,
                2 | 4 => value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
                3 => value.as_str() == if self.cancel { "readTextCancel" } else { "readText" },
                _ => false,
            };
            if !valid { return Err(invalid()); }
            let mut selected = object.pop_member().ok_or_else(invalid)?;
            let semio_framework_pack_json::Value::String(value) = &mut selected.1 else { return Err(invalid()); };
            let binding = self.binding.as_mut().ok_or_else(invalid)?;
            match self.candidate { 0 => binding.cancellation_id = std::mem::take(value), 1 => binding.generation = std::mem::take(value), 2 => binding.handle = std::mem::take(value), 3 => {}, 4 => binding.revision = std::mem::take(value), 5 => binding.window_id = std::mem::take(value), 6 => binding.window_kind_id = std::mem::take(value), _ => return Err(invalid()) }
            *member = Some(selected); self.required |= bit; self.candidate = 0; self.position = 0; self.value_position = 0; Ok(progress)
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text binding decode receipt") }
    }
    pub fn take_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<TextBinding>>(), depth: 1, ..Default::default() } }
    pub const fn take_work_demand() -> u64 { 1 }
    pub fn take(&mut self, output: &mut Option<TextBinding>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if !self.complete || self.binding.is_none() || output.is_some() { return Err(invalid()); }
            let demand = Self::take_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < Self::take_work_demand() { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid()); }
            *output = self.binding.take();
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text binding handback receipt") }
    }
}

#[derive(semio_framework_value::RetireOwned)]
pub struct TextStroke { pub cap: &'static str, pub color: [f64; 4], pub dash: TextDash, pub join: &'static str, pub width: f64 }
impl Tree for TextStroke {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::Object(5)) }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<Text<'_>, ValueError> { ["cap", "color", "dash", "join", "width"].get(ordinal).copied().map(Text::from).ok_or_else(invalid) }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn Tree, ValueError> { match ordinal { 0 => Ok(&self.cap), 1 => Ok(&self.color), 2 => Ok(&self.dash), 3 => Ok(&self.join), 4 => Ok(&self.width), _ => Err(invalid()) } }
}

/// ➖️ The dash and gap lengths of a text outline, written as a JSON array.
#[derive(semio_framework_value::RetireOwned)]
pub struct TextDash(pub StrokeDash);
impl Tree for TextDash {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::Array(self.0.lengths().len())) }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn Tree, ValueError> { self.0.lengths().get(ordinal).map(|length| length as &dyn Tree).ok_or_else(invalid) }
}

#[derive(semio_framework_value::RetireOwned)]
pub struct TextReplyBody {
    pub content: String,
    pub family: &'static str,
    pub fill: Option<[f64; 4]>,
    pub opacity: f64,
    pub size: f64,
    pub stroke: Option<TextStroke>,
    pub transform: [f64; 6],
    pub x: f64,
    pub y: f64,
}
impl Tree for TextReplyBody {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::Object(9)) }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<Text<'_>, ValueError> { ["content", "family", "fill", "opacity", "size", "stroke", "transform", "x", "y"].get(ordinal).copied().map(Text::from).ok_or_else(invalid) }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn Tree, ValueError> { match ordinal { 0 => Ok(&self.content), 1 => Ok(&self.family), 2 => Ok(&self.fill), 3 => Ok(&self.opacity), 4 => Ok(&self.size), 5 => Ok(&self.stroke), 6 => Ok(&self.transform), 7 => Ok(&self.x), 8 => Ok(&self.y), _ => Err(invalid()) } }
}

#[derive(semio_framework_value::RetireOwned)]
pub struct Decimal(pub DrawingTextDecimal);
impl Tree for Decimal { fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::String(self.0.as_str())) } }

/// 🖼️ Carries the exact caller authority, source owner, and authored text to the wire cursor.
#[derive(semio_framework_value::RetireOwned)]
pub struct TextReply { pub binding: SharedOriginalStorage<TextBinding>, pub epoch: Decimal, pub owner: Decimal, pub text: TextReplyBody }
impl TextReply {
    pub fn admit_demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<SharedOriginalStorage<TextBinding>>>() + std::mem::size_of::<Option<DrawingTextTransferOutput>>() + 2 * std::mem::size_of::<Option<DrawingTextDecimal>>() + std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() } }
    pub const fn admit_work_demand() -> u64 { 128 }
    pub fn admit(binding: &mut Option<SharedOriginalStorage<TextBinding>>, source: &mut Option<DrawingTextTransferOutput>, owner: &mut Option<DrawingTextDecimal>, epoch: &mut Option<DrawingTextDecimal>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if binding.is_none() || source.is_none() || owner.is_none() || epoch.is_none() || output.is_some() { return Err(invalid()); }
            let demand = Self::admit_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < Self::admit_work_demand() { return Ok(None); }
            if !effect.performed(Self::admit_work_demand())? { return Err(invalid()); }
            let original = source.as_ref().unwrap();
            if binding.as_ref().unwrap().get().handle.as_bytes() != original.handle.as_slice() || owner.as_ref().unwrap().as_str().parse::<u64>().ok() != Some(original.owner) || epoch.as_ref().unwrap().as_str().parse::<u64>().ok() != Some(original.epoch) { return Err(invalid()); }
            let binding = binding.take().unwrap();
            let source = source.take().unwrap();
            let view = source.view;
            *output = Some(Self { binding, owner: Decimal(owner.take().unwrap()), epoch: Decimal(epoch.take().unwrap()), text: TextReplyBody { content: source.content, family: view.family.as_str(), x: view.x, y: view.y, size: view.size, transform: view.transform, opacity: view.opacity, fill: view.fill, stroke: view.stroke.map(|stroke| TextStroke { cap: match stroke.cap { LineCap::Butt => "butt", LineCap::Round => "round", LineCap::Square => "square" }, color: stroke.color, dash: TextDash(stroke.dash), join: match stroke.join { LineJoin::Miter => "miter", LineJoin::Round => "round", LineJoin::Bevel => "bevel" }, width: stroke.width }) } });
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text reply admission receipt") }
    }
}
impl Tree for TextReply {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::Object(10)) }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<Text<'_>, ValueError> { ["cancellationId", "epoch", "generation", "handle", "kind", "owner", "revision", "text", "windowId", "windowKindId"].get(ordinal).copied().map(Text::from).ok_or_else(invalid) }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn Tree, ValueError> { match ordinal { 0 => Ok(&self.binding.get().cancellation_id), 1 => Ok(&self.epoch), 2 => Ok(&self.binding.get().generation), 3 => Ok(&self.binding.get().handle), 4 => Ok(&"readTextResult"), 5 => Ok(&self.owner), 6 => Ok(&self.binding.get().revision), 7 => Ok(&self.text), 8 => Ok(&self.binding.get().window_id), 9 => Ok(&self.binding.get().window_kind_id), _ => Err(invalid()) } }
}
impl OriginalDomainProjection for TextReply {
    fn projection_identity(&self) -> usize { self.binding.get().handle.as_ptr() as usize }
    fn projection_view(&self, path: &[usize]) -> Result<View<'_>, ValueError> {
        let mut original: &dyn Tree = self;
        for ordinal in path { original = original.canonical_tree_child(*ordinal)?; }
        match original.canonical_tree_node()? {
            Node::Null => Ok(View::IntrinsicNull),
            Node::Bool(value) => Ok(View::IntrinsicBool(value)),
            Node::I64(value) => Ok(View::IntrinsicNumber(semio_framework_value::Number::Int(value))),
            Node::U64(value) => Ok(View::IntrinsicNumber(semio_framework_value::Number::UInt(value))),
            Node::F32(value) => Ok(View::IntrinsicNumber(semio_framework_value::Number::Float(f64::from(value)))),
            Node::F64(value) => Ok(View::IntrinsicNumber(semio_framework_value::Number::Float(value))),
            Node::String(value) | Node::Text(Text::Contiguous(value)) => Ok(View::IntrinsicText(value)),
            Node::Array(length) => Ok(View::IntrinsicArray(length)),
            Node::Object(length) => Ok(View::IntrinsicObject(length)),
            _ => Err(invalid()),
        }
    }
    fn projection_key(&self, path: &[usize], ordinal: usize) -> Result<&str, ValueError> {
        let mut original: &dyn Tree = self;
        for child in path { original = original.canonical_tree_child(*child)?; }
        match original.canonical_tree_key(ordinal)? { Text::Contiguous(key) => Ok(key), _ => Err(invalid()) }
    }
}

/// 🛑️ A cancellation acknowledgment echoes the exact authority that was canceled.
#[derive(semio_framework_value::RetireOwned)]
pub struct TextCancelled { pub binding: SharedOriginalStorage<TextBinding> }
impl Tree for TextCancelled {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::Object(7)) }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<Text<'_>, ValueError> { ["cancellationId", "generation", "handle", "kind", "revision", "windowId", "windowKindId"].get(ordinal).copied().map(Text::from).ok_or_else(invalid) }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn Tree, ValueError> { match ordinal { 0 => Ok(&self.binding.get().cancellation_id), 1 => Ok(&self.binding.get().generation), 2 => Ok(&self.binding.get().handle), 3 => Ok(&"readTextCancelled"), 4 => Ok(&self.binding.get().revision), 5 => Ok(&self.binding.get().window_id), 6 => Ok(&self.binding.get().window_kind_id), _ => Err(invalid()) } }
}
impl OriginalDomainProjection for TextCancelled {
    fn projection_identity(&self) -> usize { self.binding.get().handle.as_ptr() as usize }
    fn projection_view(&self, path: &[usize]) -> Result<View<'_>, ValueError> {
        let mut original: &dyn Tree = self;
        for ordinal in path { original = original.canonical_tree_child(*ordinal)?; }
        match original.canonical_tree_node()? { Node::String(value) | Node::Text(Text::Contiguous(value)) => Ok(View::IntrinsicText(value)), Node::Object(length) => Ok(View::IntrinsicObject(length)), _ => Err(invalid()) }
    }
    fn projection_key(&self, path: &[usize], ordinal: usize) -> Result<&str, ValueError> {
        let mut original: &dyn Tree = self;
        for child in path { original = original.canonical_tree_child(*child)?; }
        match original.canonical_tree_key(ordinal)? { Text::Contiguous(key) => Ok(key), _ => Err(invalid()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
    fn grant(d: RetirementDemand) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth } }
    fn pump<R>(d: RetirementDemand, work: u64, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> R { semio_framework_job::OriginalRetirementPump::new().turn(work, u64::MAX, || Some(0), grant(d)).unwrap().with_effect(f).unwrap().unwrap().0 }
    fn decimal(value: u64) -> DrawingTextDecimal { let mut out = None; pump(DrawingTextDecimal::demand(), DrawingTextDecimal::work_demand(), |effect| DrawingTextDecimal::write(value, &mut out, effect)).result.unwrap(); out.unwrap() }
    #[test]
    fn request_json_cursor_keeps_source_and_closes_after_handback() {
        let source = br#"{"kind":"readText"}"#;
        let mut read = None;
        pump(TextJsonRead::admit_demand(), TextJsonRead::admit_work_demand(), |effect| TextJsonRead::admit(source, &mut read, effect)).result.unwrap().unwrap();
        let mut read = read.unwrap();
        for _ in 0..10000 {
            if read.ready() { break; }
            let demand = read.demand(source).unwrap();
            let mut proceed = |_| true;
            pump(demand, u64::MAX, |effect| read.step(source, effect, &mut proceed)).result.unwrap();
        }
        assert!(read.ready());
        let mut root = None;
        pump(TextJsonRead::take_demand(), 1, |effect| read.take_root(&mut root, effect)).result.unwrap().unwrap();
        assert!(matches!(root, Some(semio_framework_pack_json::Value::Object(_))));
        read.begin_close();
        for _ in 0..10000 {
            if read.terminal_is_empty() { break; }
            let demand = read.close_demand(4096).unwrap();
            pump(demand, u64::MAX, |effect| read.close_step(effect)).result.unwrap();
        }
        assert!(read.terminal_is_empty());
    }
    #[test]
    fn paged_wire_materializes_in_bounded_steps_and_cancels() {
        let expected = "Grüße 東京 🐈\nA&B".as_bytes();
        for stop in [None, Some(0), Some(1), Some(3)] {
            let mut source = Some(semio_framework_value::paged::PagedBytes::<{isize::MAX as usize}>::try_from_slice(expected).unwrap());
            let mut cursor = None;
            pump(WireMaterialize::admit_demand(), 1, |effect| WireMaterialize::admit(&mut source, &mut cursor, effect)).result.unwrap().unwrap();
            let mut cursor = cursor.unwrap();
            for turn in 0..100000 {
                if stop == Some(turn) || cursor.ready() { break; }
                let (demand, work) = cursor.demand(5, u64::MAX).unwrap();
                let before = cursor.copied_bytes();
                pump(demand, work, |effect| cursor.step(5, effect)).result.unwrap();
                assert!(cursor.copied_bytes() - before <= 5);
            }
            if stop.is_none() {
                assert!(cursor.ready()); let mut output = None;
                pump(WireMaterialize::take_demand(), WireMaterialize::take_work_demand(), |effect| cursor.take(&mut output, effect)).result.unwrap().unwrap();
                assert_eq!(output.unwrap(), expected);
            }
            cursor.begin_close();
            for _ in 0..100000 {
                if cursor.terminal_is_empty() { break; }
                let (demand, work) = cursor.close_demand(5).unwrap();
                pump(demand, work, |effect| cursor.close_step(5, effect)).result.unwrap();
            }
            assert!(cursor.terminal_is_empty());
        }
    }
    #[test]
    fn cancellation_ack_waits_for_exact_bound_source_close() {
        let original = TextBinding { cancellation_id: "12345".into(), generation: "10".into(), handle: "a".repeat(64), revision: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into(), window_id: "window".into(), window_kind_id: "generation2d".into() };
        let input = format!(r#"{{"kind":"readTextCancel","windowId":"window","windowKindId":"generation2d","generation":"10","revision":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","handle":"{}","cancellationId":"12345"}}"#, original.handle);
        let source = input.as_bytes(); let ample = RetirementDemand { copy_bytes: 65536, capacity_bytes: 65536, release_bytes: 65536, depth: 256 };
        let mut cancel = None; pump(TextCancellation::admit_demand(), 1, |effect| TextCancellation::admit(&mut cancel, effect)).result.unwrap().unwrap();
        let mut cancel = cancel.unwrap();
        for _ in 0..100000 { if cancel.matched() { break; } let mut proceed = |_| true; pump(ample, u64::MAX, |effect| cancel.step(source, Some(&original), false, effect, &mut proceed)).result.unwrap(); }
        assert!(cancel.matched()); assert!(!cancel.ready());
        for _ in 0..100000 { if cancel.ready() { break; } let mut proceed = |_| true; pump(ample, u64::MAX, |effect| cancel.step(source, Some(&original), true, effect, &mut proceed)).result.unwrap(); }
        assert!(cancel.ready()); let mut wire = None; pump(TextCancellation::take_demand(), 1, |effect| cancel.take(&mut wire, effect)).result.unwrap().unwrap(); assert!(!wire.unwrap().is_empty());
        cancel.begin_close(); assert!(cancel.terminal_is_empty());
    }
    #[test]
    fn invocation_projects_real_text_through_paid_wire() {
        use flow_extension_sdk::DrawingKernel;
        let handle = flow_extension_sdk::with_drawing_kernel(|kernel| Ok(kernel.text(10.0, 20.0, "Grüße 東京 🐈", 14.0, flow_extension_sdk::DrawingFontFamily::NotoEmoji).unwrap())).unwrap();
        let input = format!(r#"{{"kind":"readText","windowId":"window","windowKindId":"generation2d","generation":"10","revision":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","handle":"{}","cancellationId":"12345"}}"#, handle.as_str());
        let source = input.as_bytes();
        let ample = RetirementDemand { copy_bytes: 65536, capacity_bytes: 65536, release_bytes: 65536, depth: 256 };
        let mut invocation = None;
        pump(TextInvocation::admit_demand(), TextInvocation::admit_work_demand(), |effect| TextInvocation::admit(&mut invocation, effect)).result.unwrap().unwrap();
        let mut invocation = invocation.unwrap();
        for _ in 0..100000 {
            if invocation.ready() { break; }
            let mut proceed = |_| true;
            pump(ample, u64::MAX, |effect| invocation.step(source, effect, &mut proceed)).result.unwrap();
        }
        assert!(invocation.ready());
        let mut wire = None;
        pump(TextInvocation::take_demand(), 1, |effect| invocation.take(&mut wire, effect)).result.unwrap().unwrap();
        assert!(!wire.unwrap().is_empty());
        invocation.begin_close();
        for _ in 0..100000 {
            if invocation.terminal_is_empty() { break; }
            let mut proceed = |_| true;
            pump(ample, u64::MAX, |effect| invocation.close_step(source, effect, &mut proceed)).result.unwrap();
        }
        assert!(invocation.terminal_is_empty());
    }
    #[test]
    fn source_owner_transfers_real_draw_text_and_closes() {
        use flow_extension_sdk::DrawingKernel;
        let handle = flow_extension_sdk::with_drawing_kernel(|kernel| Ok(kernel.text(10.0, 20.0, "Grüße 東京 🐈", 14.0, flow_extension_sdk::DrawingFontFamily::NotoEmoji).unwrap())).unwrap();
        let binding = TextBinding { cancellation_id: "12345".into(), generation: "10".into(), handle: handle.as_str().into(), revision: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into(), window_id: "window".into(), window_kind_id: "generation2d".into() };
        let mut read = None;
        pump(TextSceneSourceRead::admit_demand(), TextSceneSourceRead::admit_work_demand(), |effect| TextSceneSourceRead::admit(&binding, &mut read, effect)).result.unwrap().unwrap();
        let mut read = read.unwrap();
        for _ in 0..100000 {
            if read.ready() { break; }
            let Some((demand, _)) = read.demand(4096, u64::MAX).unwrap() else { continue; };
            pump(demand, u64::MAX, |effect| read.step(4096, effect)).result.unwrap();
        }
        assert!(read.ready());
        let mut output = None;
        pump(TextSceneSourceRead::take_demand(), 1, |effect| read.take(&mut output, effect)).result.unwrap().unwrap();
        let output = output.unwrap();
        assert_eq!(output.content, "Grüße 東京 🐈");
        assert_eq!(output.view.family, flow_extension_sdk::DrawingFontFamily::NotoEmoji);
        read.begin_close();
        for _ in 0..100000 {
            if read.terminal_is_empty() { break; }
            let (demand, _) = read.close_demand(4096).unwrap();
            pump(demand, u64::MAX, |effect| read.close_step(4096, effect)).result.unwrap();
        }
        assert!(read.terminal_is_empty());
    }
    #[test]
    fn owned_request_completes_and_retires_incrementally() {
        let input = format!(r#"{{"kind":"readText","windowId":"window","windowKindId":"generation2d","generation":"10","revision":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","handle":"{}","cancellationId":"12345"}}"#, "a".repeat(64));
        let source = input.as_bytes();
        let mut read = None;
        pump(TextRequestRead::admit_demand(), TextRequestRead::admit_work_demand(), |effect| TextRequestRead::admit(source, false, &mut read, effect)).result.unwrap().unwrap();
        let mut read = read.unwrap();
        for _ in 0..100000 {
            if read.ready() { break; }
            let demand = read.demand(source, 4096).unwrap(); let mut proceed = |_| true;
            pump(demand, u64::MAX, |effect| read.step(source, effect, &mut proceed)).result.unwrap();
        }
        assert!(read.ready());
        let mut binding = None;
        pump(TextRequestRead::take_demand(), 1, |effect| read.take(&mut binding, effect)).result.unwrap().unwrap();
        assert_eq!(binding.unwrap().generation, "10");
        read.begin_close();
        for _ in 0..100000 {
            if read.terminal_is_empty() { break; }
            let demand = read.demand(source, 4096).unwrap(); let mut proceed = |_| true;
            pump(demand, u64::MAX, |effect| read.step(source, effect, &mut proceed)).result.unwrap();
        }
        assert!(read.terminal_is_empty());
    }
    #[test]
    fn owned_request_cancellation_retires_partial_input() {
        let source = br#"{"kind":"readText","windowId":"window"}"#;
        for stop in [0, 5, 25] {
            let mut read = None;
            pump(TextRequestRead::admit_demand(), TextRequestRead::admit_work_demand(), |effect| TextRequestRead::admit(source, false, &mut read, effect)).result.unwrap().unwrap();
            let mut read = read.unwrap();
            for _ in 0..stop { let demand = read.demand(source, 4096).unwrap(); let mut proceed = |_| true; pump(demand, u64::MAX, |effect| read.step(source, effect, &mut proceed)).result.unwrap(); }
            read.begin_close();
            for _ in 0..100000 {
                if read.terminal_is_empty() { break; }
                let demand = read.demand(source, 4096).unwrap(); let mut proceed = |_| true;
                pump(demand, u64::MAX, |effect| read.step(source, effect, &mut proceed)).result.unwrap();
            }
            assert!(read.terminal_is_empty());
        }
    }
    #[test]
    fn request_binding_decodes_incrementally_and_preserves_identities() {
        let input = format!(r#"{{"kind":"readText","windowId":"window","windowKindId":"generation2d","generation":"10","revision":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","handle":"{}","cancellationId":"12345"}}"#, "a".repeat(64));
        let mut root = semio_framework_pack_json::parse(&input, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut decoder = TextBindingDecode::new(false);
        let mut member = None;
        for _ in 0..10000 {
            if decoder.complete() { break; }
            pump(TextBindingDecode::demand(), TextBindingDecode::work_demand(), |effect| decoder.step(&mut root, &mut member, effect)).result.unwrap();
            drop(member.take());
        }
        assert!(decoder.complete());
        let mut binding = None;
        let demand = RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<TextBinding>>(), depth: 1, ..Default::default() };
        pump(demand, 1, |effect| decoder.take(&mut binding, effect)).result.unwrap().unwrap();
        let binding = binding.unwrap();
        assert_eq!((binding.generation.as_str(), binding.revision.as_str(), binding.handle.as_str()), ("10", "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "a".repeat(64).as_str()));
        assert_eq!((binding.window_id.as_str(), binding.window_kind_id.as_str(), binding.cancellation_id.as_str()), ("window", "generation2d", "12345"));
        let mut key = None;
        pump(TextBinding::key_demand(), TextBinding::key_work_demand(), |effect| binding.key_into(&mut key, effect)).result.unwrap().unwrap();
        assert_eq!(key.unwrap(), [b'a'; 64]);
    }
    #[test]
    fn cancellation_matches_all_binding_fields_incrementally() {
        fn binding(revision: &str) -> TextBinding { TextBinding { cancellation_id: "12345".into(), generation: "10".into(), handle: "a".repeat(64), revision: revision.into(), window_id: "window".into(), window_kind_id: "generation2d".into() } }
        let original = binding("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
        for (candidate, expected) in [(binding("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"), true), (binding("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbc"), false)] {
            let mut matching = TextBindingMatch::default();
            for _ in 0..1000 {
                if matching.result().is_some() { break; }
                pump(TextBindingMatch::demand(), TextBindingMatch::work_demand(), |effect| matching.step(&original, &candidate, effect)).result.unwrap();
            }
            assert_eq!(matching.result(), Some(expected));
        }
    }
    #[test]
    fn projected_reply_keeps_binding_unicode_and_affine() {
        let mut binding = Some(TextBinding { cancellation_id: "12345".into(), generation: "10".into(), handle: "a".repeat(64), revision: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into(), window_id: "window".into(), window_kind_id: "generation2d".into() });
        let mut source = Some(DrawingTextTransferOutput { content: "Grüße 東京 🐈\nA&B".into(), view: flow_extension_sdk::TextSceneView { x: 10.0, y: 20.0, size: 14.0, family: flow_extension_sdk::DrawingFontFamily::NotoEmoji, transform: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0], opacity: 1.0, fill: None, stroke: None }, handle: [b'a'; 64], owner: 9, epoch: 17 });
        let mut shared = None;
        pump(SharedOriginalStorage::<TextBinding>::source_admission_demand().unwrap(), SharedOriginalStorage::<TextBinding>::source_admission_work_demand(), |effect| SharedOriginalStorage::admit_from(&mut binding, &mut shared, effect)).result.unwrap();
        let mut owner = Some(decimal(9)); let mut epoch = Some(decimal(17)); let mut reply = None;
        let turn = pump(TextReply::admit_demand(), TextReply::admit_work_demand(), |effect| TextReply::admit(&mut shared, &mut source, &mut owner, &mut epoch, &mut reply, effect));
        assert!(turn.result.unwrap().is_some());
        let reply = reply.unwrap();
        assert!(matches!(reply.projection_view(&[1]).unwrap(), View::IntrinsicText("17")));
        assert!(matches!(reply.projection_view(&[5]).unwrap(), View::IntrinsicText("9")));
        assert!(matches!(reply.projection_view(&[7, 0]).unwrap(), View::IntrinsicText("Grüße 東京 🐈\nA&B")));
        assert!(matches!(reply.projection_view(&[7, 6]).unwrap(), View::IntrinsicArray(6)));
        assert_eq!(reply.projection_key(&[], 9).unwrap(), "windowKindId");
        let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::new(reply).unwrap_or_else(|_| panic!("text reply retirement unsupported"));
        for _ in 0..100000 {
            if retirement.terminal_is_empty() { break; }
            let demand = retirement.selected_demand(4096).unwrap();
            let work = retirement.next_computational_work(4096).unwrap();
            if let RetainedWorkPoll::Complete(turn) = pump(demand, work, |effect| retirement.step(4096, effect)) { turn.result.unwrap(); }
        }
        assert!(retirement.terminal_is_empty());
    }
}
