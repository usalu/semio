//! 🧩️ Draft retained structured contribution source; not a live module.
pub mod source {
use super::super::*;
#[derive(Clone, Copy, Debug, Default)]
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Frame { index: usize, next: usize, entered: bool, key_emitted: bool }
#[derive(Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
#[value(send_only)]
enum CursorError { Depth, Capacity, ChangedSource }
enum Event<'a> { Value(&'a DslValue, usize), Key(&'a str, usize), Edge, Done }
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct TreeCursor { frames: Vec<Frame>, maximum_depth: usize, done: bool }
impl TreeCursor {
    fn from_reserved(frames: Vec<Frame>, maximum_depth: usize) -> Result<Self, (CursorError, Vec<Frame>)> {
        if maximum_depth == 0 { return Err((CursorError::Depth, frames)); }
        if !frames.is_empty() || frames.capacity() < maximum_depth { return Err((CursorError::Capacity, frames)); }
        let mut cursor = Self { frames, maximum_depth, done: false };
        cursor.frames.push(Frame::default());
        Ok(cursor)
    }
    fn current<'a>(&self, root: &'a DslValue) -> Result<&'a DslValue, CursorError> {
        let mut value = root;
        for frame in self.frames.iter().skip(1) {
            value = match value { DslValue::Array(items) => items.get(frame.index), DslValue::Object(items) => items.get(frame.index).map(|(_, value)| value), _ => None }.ok_or(CursorError::ChangedSource)?;
        }
        Ok(value)
    }
    fn current_text<'a>(&self, root: &'a DslValue, key: bool) -> Result<&'a str, CursorError> {
        match (key, self.current(root)?) {
            (false, DslValue::String(value)) => Ok(value),
            (true, DslValue::Object(items)) => items.get(self.frames.last().ok_or(CursorError::ChangedSource)?.next).map(|(key, _)| key.as_str()).ok_or(CursorError::ChangedSource),
            _ => Err(CursorError::ChangedSource),
        }
    }
    fn step<'a>(&mut self, root: &'a DslValue) -> Result<Event<'a>, CursorError> {
        if self.done { return Ok(Event::Done); }
        let mut value = root;
        for frame in self.frames.iter().skip(1) {
            value = match value {
                DslValue::Array(items) => items.get(frame.index),
                DslValue::Object(items) => items.get(frame.index).map(|(_, value)| value),
                _ => None,
            }.ok_or(CursorError::ChangedSource)?;
        }
        let depth = self.frames.len();
        let frame = self.frames.last_mut().ok_or(CursorError::ChangedSource)?;
        if !frame.entered { frame.entered = true; return Ok(Event::Value(value, depth)); }
        let length = match value { DslValue::Array(items) => items.len(), DslValue::Object(items) => items.len(), _ => 0 };
        if frame.next == length {
            self.frames.pop();
            if self.frames.is_empty() { self.done = true; return Ok(Event::Done); }
            return Ok(Event::Edge);
        }
        if frame.next > length { return Err(CursorError::ChangedSource); }
        if let DslValue::Object(items) = value {
            if !frame.key_emitted {
                frame.key_emitted = true;
                return Ok(Event::Key(&items[frame.next].0, depth));
            }
        }
        if depth >= self.maximum_depth { return Err(CursorError::Depth); }
        if self.frames.len() == self.frames.capacity() { return Err(CursorError::Capacity); }
        let frame = self.frames.last_mut().unwrap();
        let index = frame.next;
        frame.next += 1;
        frame.key_emitted = false;
        self.frames.push(Frame { index, ..Frame::default() });
        Ok(Event::Edge)
    }
}

#[derive(Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
#[value(send_only)]
enum MetricError { Cursor(CursorError), Items, StringBytes, ChangedSource, DuplicateKey }
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct KeyCheck { target: usize, prior: usize, offset: usize }
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct TreeMetrics { cursor: TreeCursor, items: usize, maximum_items: usize, maximum_string_bytes: usize, refusal: Option<MetricError>, text: Option<(bool, EscapedLength)>, key_check: Option<KeyCheck> }
impl TreeMetrics {
    fn step(&mut self, root: &DslValue) -> Result<bool, &MetricError> {
        if self.refusal.is_some() { return Err(self.refusal.as_ref().unwrap()); }
        if let Some((key, metric)) = self.text.as_mut() {
            let text = match self.cursor.current_text(root, *key) { Ok(text) => text, Err(error) => { self.refusal = Some(MetricError::Cursor(error)); return Err(self.refusal.as_ref().unwrap()); } };
            match metric.step(text) {
                Ok(true) => self.text = None,
                Ok(false) => {},
                Err(TextError::Limit) => { self.refusal = Some(MetricError::StringBytes); return Err(self.refusal.as_ref().unwrap()); },
                Err(TextError::ChangedSource) => { self.refusal = Some(MetricError::ChangedSource); return Err(self.refusal.as_ref().unwrap()); },
            }
            return Ok(false);
        }
        if let Some(check) = self.key_check.as_mut() {
            let rows = match self.cursor.current(root) { Ok(DslValue::Object(rows)) => rows, _ => { self.refusal = Some(MetricError::ChangedSource); return Err(self.refusal.as_ref().unwrap()); } };
            if check.prior == check.target { self.key_check = None; return Ok(false); }
            let Some((target, _)) = rows.get(check.target) else { self.refusal = Some(MetricError::ChangedSource); return Err(self.refusal.as_ref().unwrap()); };
            let Some((prior, _)) = rows.get(check.prior) else { self.refusal = Some(MetricError::ChangedSource); return Err(self.refusal.as_ref().unwrap()); };
            if target.len() != prior.len() { check.prior += 1; check.offset = 0; return Ok(false); }
            let end = check.offset.saturating_add(64).min(target.len());
            if target.as_bytes()[check.offset..end] != prior.as_bytes()[check.offset..end] { check.prior += 1; check.offset = 0; return Ok(false); }
            if end == target.len() { self.refusal = Some(MetricError::DuplicateKey); return Err(self.refusal.as_ref().unwrap()); }
            check.offset = end;
            return Ok(false);
        }
        let event = match self.cursor.step(root) {
            Ok(event) => event,
            Err(error) => { self.refusal = Some(MetricError::Cursor(error)); return Err(self.refusal.as_ref().unwrap()); }
        };
        let string = match event {
            Event::Value(DslValue::String(value), _) => Some((false, value.as_str())),
            Event::Key(value, _) => Some((true, value)),
            Event::Value(DslValue::Bytes(value), _) => {
                let encoded = value.len().checked_add(2).and_then(|length| (length / 3).checked_mul(4));
                if encoded.is_none_or(|length| length > self.maximum_string_bytes) { self.refusal = Some(MetricError::StringBytes); return Err(self.refusal.as_ref().unwrap()); }
                None
            },
            Event::Value(_, _) => None,
            Event::Edge => return Ok(false),
            Event::Done => return Ok(true),
        };
        self.items = match self.items.checked_add(1) {
            Some(items) if items <= self.maximum_items => items,
            _ => { self.refusal = Some(MetricError::Items); return Err(self.refusal.as_ref().unwrap()); }
        };
        if let Some((key, value)) = string {
            if key { self.key_check = Some(KeyCheck { target: self.cursor.frames.last().unwrap().next, prior: 0, offset: 0 }); }
            self.text = Some((key, EscapedLength::new(value, self.maximum_string_bytes)));
        }
        Ok(false)
    }
}


#[derive(Debug, PartialEq, Eq)]
enum TextError { ChangedSource, Limit }
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct EscapedLength { address: usize, length: usize, offset: usize, encoded: usize, limit: usize, failed: bool }
impl EscapedLength {
    fn new(text: &str, limit: usize) -> Self { Self { address: text.as_ptr() as usize, length: text.len(), offset: 0, encoded: 0, limit, failed: false } }
    fn step(&mut self, text: &str) -> Result<bool, TextError> {
        if self.failed { return Err(TextError::Limit); }
        if (text.as_ptr() as usize, text.len()) != (self.address, self.length) { return Err(TextError::ChangedSource); }
        for _ in 0..64 {
            let Some(&byte) = text.as_bytes().get(self.offset) else { return Ok(true); };
            let extent = match byte { b'"' | b'\\' | 8 | 9 | 10 | 12 | 13 => 2, 0..=31 => 6, _ => 1 };
            let Some(encoded) = self.encoded.checked_add(extent).filter(|bytes| *bytes <= self.limit) else { self.failed = true; return Err(TextError::Limit); };
            self.encoded = encoded;
            self.offset += 1;
        }
        Ok(self.offset == self.length)
    }
}

fn structured_addressed(entry: &DslValue, policy: Contributions) -> bool {
    let Some(topic) = topic(entry) else { return false; };
    if field(topic, "topic").and_then(DslValue::as_str) != Some(policy.topic) { return false; }
    let Some(payload) = field(topic, "payload") else { return false; };
    if !matches!(payload, DslValue::Object(_)) || field(payload, "appId").and_then(DslValue::as_str) != Some(policy.app_id) { return false; }
    policy.payload_fields.iter().all(|name| match field(payload, name) {
        Some(value) if value.as_str().is_some() => true,
        Some(DslValue::Object(labels)) if *name == "label" => !labels.is_empty() && labels.len() <= 16 && labels.iter().enumerate().all(|(index, (language, value))| !language.is_empty() && language.len() <= 35 && value.as_str().is_some() && !labels[..index].iter().any(|(previous, _)| previous == language)),
        _ => false,
    })
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct StructuredOwners {
    args: Option<DslValue>,
    metrics: Option<TreeMetrics>,
    selected: Option<Vec<usize>>,
    writer: Option<JsonBorrowedWriteCursor>,
    encoding: Option<NativeEncodeContinuation>,
    text: Option<String>,
    shared: Option<semio_framework_value::SharedUtf8>,
    catalog: Option<Vec<semio_framework_value::SharedUtf8>>,
    accepted: Option<Vec<usize>>,
    transfer_marker: Option<()>,
    unit: Option<()>,
}

/// 🧳️ Holds the accepted source and every partially produced catalog owner.
pub struct StructuredContributionSource {
    policy: Contributions,
    input_limit: usize,
    entry_limit: usize,
    output_limit: usize,
    binding: OriginalSourceBinding,
    decoder: (NativeAllocationIdentity, u64),
    owners: ManuallyDrop<Option<StructuredOwners>>,
    construction: OriginalConstructionAdmission,
    retirement: RetainedCloneClose,
    body: usize,
    allocation: usize,
    phase: u8,
    input_complete: bool,
    index: usize,
    compare: usize,
    duplicate: bool,
    output_bytes: usize,
    writer_started: bool,
    writer_index: Option<usize>,
    entry_measured: bool,
    entry_skipped: bool,
    catalog_index: usize,
    catalog_complete: bool,
    catalog_transferring: bool,
    unit_demand: Option<RetirementDemand>,
    accepted_born: bool,
    catalog_born: bool,
    shared_born: bool,
    candidate_checked: bool,
    retire_writer: bool,
    closing: bool,
}
impl StructuredContributionSource {
    /// 🎟️ Moves the actual argument owner only after its construction is funded.
    pub fn admit(policy: Contributions, input_limit: usize, entry_limit: usize, output_limit: usize, args: &mut Option<DslValue>, cx: &mut StepContext<'_>, admission: &mut OriginalConstructionAdmission, output: &mut Option<Box<Self>>) -> Result<bool, OriginalTurnFailure> {
        if policy.maximum_depth == 0 || policy.maximum_items == 0 || policy.maximum_string_bytes == 0 || input_limit == 0 || output_limit < 2 { return Err(invalid().into()); }
        let d = RetirementDemand { capacity_bytes: size_of::<Self>(), ..fixed::<(Self, Option<DslValue>, Option<DslValue>)>() };
        let binding = OriginalSourceBinding::borrow(cx);
        let body = cx.retained_grant().maximum_copy_bytes;
        let allocation = cx.retained_grant().maximum_capacity_bytes;
        let settled = built_with(cx, admission, output, construction(d), |control| Ok((Box::new(Self {
            policy, input_limit, entry_limit, output_limit, binding,
            decoder: (control.ledger_identity(), control.retirement_recipient_identity().ok_or_else(invalid)?),
            owners: ManuallyDrop::new(Some(StructuredOwners { args: args.take(), metrics: None, selected: None, writer: None, encoding: None, text: None, shared: None, catalog: None, accepted: None, transfer_marker: None, unit: None })),
            construction: Default::default(), retirement: Default::default(), body, allocation, phase: 0, input_complete: false, index: 0, compare: 0, duplicate: false, output_bytes: 2, writer_started: false, writer_index: None, entry_measured: false, entry_skipped: false, catalog_index: 0, catalog_complete: false, catalog_transferring: false, unit_demand: None, accepted_born: false, catalog_born: false, shared_born: false, candidate_checked: false, retire_writer: false, closing: false,
        }), receipt(d))))?;
        Ok(adopted(settled, admission, output, |owner| &mut owner.construction))
    }
    fn unit(&mut self, cx: &mut StepContext<'_>, admission: &mut OriginalConstructionAdmission, demand: RetirementDemand, apply: impl FnOnce(&mut Self) -> Result<RetainedCloneProgress, ValueError>) -> Result<bool, OriginalTurnFailure> {
        let mut unit = self.owners.as_mut().ok_or_else(invalid)?.unit.take();
        let result = built(cx, admission, &mut unit, construction(demand), || apply(self).map(|progress| ((), progress)));
        self.owners.as_mut().ok_or_else(invalid)?.unit = unit;
        let settled = result?;
        if settled { self.owners.as_mut().ok_or_else(invalid)?.unit.take(); self.unit_demand = None; }
        else if self.owners.as_ref().and_then(|owner| owner.unit.as_ref()).is_some() { self.unit_demand = Some(demand); }
        Ok(settled)
    }
    fn resume_unit(&mut self, cx: &mut StepContext<'_>, admission: &mut OriginalConstructionAdmission) -> Result<bool, OriginalTurnFailure> {
        let Some(demand) = self.unit_demand else { return Ok(false); };
        self.unit(cx, admission, demand, |_| Err(invalid()))?;
        Ok(true)
    }
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.binding.matches(cx) || cx.native_receiving_identity() != Some(self.decoder) { return Err(invalid().into()); }
        Ok(())
    }
    pub fn args(&self) -> Option<&DslValue> { self.owners.as_ref().and_then(|owner| owner.args.as_ref()) }
    fn root(&self) -> Option<&DslValue> { self.args().and_then(|args| args.get("entries")) }
    pub fn entries(&self) -> Option<&[DslValue]> {
        if !self.input_complete { return None; }
        match self.root()? { DslValue::Array(entries) => Some(entries), _ => None }
    }
    /// 🚶️ Advances one admitted tree measurement unit without borrowing the source across turns.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let mut admission = std::mem::take(&mut self.construction);
        let result = self.advance_inner(cx, &mut admission);
        self.construction = admission;
        result
    }
    fn advance_inner(&mut self, cx: &mut StepContext<'_>, admission: &mut OriginalConstructionAdmission) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing { return Err(invalid().into()); }
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "structured contribution source was cancelled").into()); }
        if self.resume_unit(cx, admission)? { return Ok(false); }
        if self.phase >= 5 && self.phase != 20 { self.input_complete = true; return Ok(true); }
        if self.phase == 0 {
            let capacity = self.policy.maximum_depth.checked_mul(size_of::<Frame>()).ok_or_else(invalid)?;
            if capacity > self.allocation { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "structured tree frontier exceeds admitted allocation").into()); }
            let demand = RetirementDemand { capacity_bytes: capacity, ..fixed::<(TreeMetrics, Vec<Frame>)>() };
            let mut metric = self.owners.as_mut().ok_or_else(invalid)?.metrics.take();
            let settled = built(cx, admission, &mut metric, construction(demand), || {
                let mut frames = Vec::new();
                frames.try_reserve_exact(self.policy.maximum_depth).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "structured tree frontier allocation refused"))?;
                let actual = frames.capacity() * size_of::<Frame>();
                let cursor = TreeCursor::from_reserved(frames, self.policy.maximum_depth).expect("newly reserved frontier meets its declared capacity");
                Ok((TreeMetrics { cursor, items: 0, maximum_items: self.policy.maximum_items, maximum_string_bytes: self.policy.maximum_string_bytes, refusal: None, text: None, key_check: None }, RetainedCloneProgress { retained_capacity_bytes: actual, ..receipt(demand) }))
            });
            self.owners.as_mut().ok_or_else(invalid)?.metrics = metric;
            if settled? { self.phase = 1; }
            return Ok(false);
        }
        if self.phase == 2 {
            if self.advance_writer(cx, admission, None)? { self.phase = 20; }
            return Ok(false);
        }
        if self.phase == 20 {
            if self.retire_current_writer(cx, admission)? { self.phase = 3; }
            return Ok(false);
        }
        if self.phase == 3 {
            let count = match self.root() { Some(DslValue::Array(entries)) => entries.len(), _ => return Err(invalid().into()) };
            let capacity = count.checked_mul(size_of::<usize>()).ok_or_else(invalid)?;
            if capacity > self.allocation { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "structured candidate list exceeds admitted allocation").into()); }
            let demand = RetirementDemand { capacity_bytes: capacity, ..fixed::<Vec<usize>>() };
            let mut selected = self.owners.as_mut().ok_or_else(invalid)?.selected.take();
            let settled = built(cx, admission, &mut selected, construction(demand), || {
                let mut values = Vec::new();
                values.try_reserve_exact(count).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "structured selection allocation refused"))?;
                let actual = values.capacity().checked_mul(size_of::<usize>()).ok_or_else(invalid)?;
                Ok((values, RetainedCloneProgress { retained_capacity_bytes: actual, ..receipt(demand) }))
            });
            self.owners.as_mut().ok_or_else(invalid)?.selected = selected;
            if settled? { self.phase = 4; }
            return Ok(false);
        }
        if self.phase == 4 {
            let demand = fixed::<(usize, usize)>();
            let settled = self.unit(cx, admission, demand, |this| {
                let owner = this.owners.as_mut().ok_or_else(invalid)?;
                let Some(DslValue::Array(entries)) = owner.args.as_ref().and_then(|args| args.get("entries")) else { return Err(invalid()); };
                if this.index == entries.len() { this.phase = 5; return Ok(receipt(demand)); }
                let entry = &entries[this.index];
                if !valid_entry(entry) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "invalid structured contribution entry")); }
                let selected = owner.selected.as_mut().ok_or_else(invalid)?;
                if structured_addressed(entry, this.policy) { selected.push(this.index); }
                this.index += 1;
                Ok(receipt(demand))
            })?;
            let _ = settled;
            if self.phase >= 5 && settled { self.input_complete = true; return Ok(true); }
            return Ok(false);
        }
        let demand = fixed::<(usize, Frame)>();
        let settled = self.unit(cx, admission, demand, |this| {
            let owner = this.owners.as_mut().ok_or_else(invalid)?;
            let root = owner.args.as_ref().and_then(|args| args.get("entries")).ok_or_else(invalid)?;
            let complete = owner.metrics.as_mut().ok_or_else(invalid)?.step(root).map_err(|_| ValueError::literal(ValueRefusalKind::OwnershipLimit, "structured contribution input exceeds declared limits"))?;
            if complete { this.phase = 2; }
            Ok(receipt(demand))
        })?;
        let _ = settled;
        Ok(self.phase >= 5 && self.phase != 20 && settled)
    }
    fn advance_writer(&mut self, cx: &mut StepContext<'_>, admission: &mut OriginalConstructionAdmission, candidate: Option<usize>) -> Result<bool, OriginalTurnFailure> {
        if !self.writer_started {
            let demand = fixed::<JsonBorrowedWriteCursor>();
            let limit = if candidate.is_some() { usize::MAX } else { self.input_limit };
            let mut writer = self.owners.as_mut().ok_or_else(invalid)?.writer.take();
            let settled = built(cx, admission, &mut writer, construction(demand), || {
                let mut writer = JsonBorrowedWriteCursor::new();
                writer.set_output_ceiling(limit);
                Ok((writer, receipt(demand)))
            });
            self.owners.as_mut().ok_or_else(invalid)?.writer = writer;
            if settled? { self.writer_started = true; self.writer_index = candidate; }
            return Ok(false);
        }
        if self.writer_index != candidate { return Err(invalid().into()); }
        if candidate.is_none() && self.owners.as_ref().and_then(|owner| owner.writer.as_ref()).and_then(|writer| writer.measured_bytes()).is_some() { return Ok(true); }
        if candidate.is_some() && (self.entry_skipped || self.owners.as_ref().and_then(|owner| owner.text.as_ref()).is_some()) { return Ok(true); }
        if candidate.is_some() && !self.entry_measured {
            if let Some(bytes) = self.owners.as_ref().and_then(|owner| owner.writer.as_ref()).and_then(|writer| writer.measured_bytes()) {
                let extra = bytes.checked_sub(2).and_then(|n| n.checked_add(usize::from(self.output_bytes > 2))).ok_or_else(invalid)?;
                let too_large = bytes > self.entry_limit || self.output_bytes.checked_add(extra).is_none_or(|n| n > self.output_limit);
                if too_large && self.policy.require_complete_output { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "host configuration exceeds its declared output extent").into()); }
                let demand = fixed::<(bool, bool)>();
                self.unit(cx, admission, demand, |owner| { owner.entry_skipped = too_large; owner.entry_measured = true; Ok(receipt(demand)) })?;
                return Ok(false);
            }
        }
        let owner = self.owners.as_ref().ok_or_else(invalid)?;
        let root = owner.args.as_ref().and_then(|args| args.get("entries")).ok_or_else(invalid)?;
        let view = View { root, selected: &[], candidate };
        let source: &dyn JsonWriteSource = if candidate.is_some() { &view } else { root };
        let demand = owner.writer.as_ref().ok_or_else(invalid)?.normal_step_demands(source)?;
        let grant = cx.retained_grant();
        if !funds(grant, demand) { return Ok(false); }
        let cancel = cx.borrowed_original_cancel_token()?;
        let clock = cx.clock_source();
        let deadline = cx.deadline_us();
        let settled = self.unit(cx, admission, demand, |this| {
            let owner = this.owners.as_mut().ok_or_else(invalid)?;
            let root = owner.args.as_ref().and_then(|args| args.get("entries")).ok_or_else(invalid)?;
            let view = View { root, selected: &[], candidate };
            let source: &dyn JsonWriteSource = if candidate.is_some() { &view } else { root };
            let mut accepted = |_| !cancel.is_cancelled_now() && clock().is_some_and(|now| now < deadline);
            let mut control = match owner.encoding.take() {
                Some(saved) => match NativeEncodeControl::resume(saved, &mut accepted) { Ok(control) => control, Err((error, saved)) => { owner.encoding = Some(saved); return Err(error); } },
                None => NativeEncodeControl::new_retained(&mut accepted),
            };
            let writer = owner.writer.as_mut().ok_or_else(invalid)?;
            let result = writer.step(source, 1, &mut control, grant);
            let progress = writer.normal_step_progress();
            owner.encoding = Some(control.pause().map_err(|(error, _)| error)?);
            if let Some(text) = result? { owner.text = Some(text); }
            Ok(progress)
        })?;
        let _ = settled;
        Ok(false)
    }
    fn retire_current_writer(&mut self, cx: &mut StepContext<'_>, admission: &mut OriginalConstructionAdmission) -> Result<bool, OriginalTurnFailure> {
        if !self.retirement.is_empty() {
            let body = self.body;
            retired_poll(cx, self.retirement.demands(body)?, |effect| self.retirement.step_granted(body, effect))?;
            return Ok(false);
        }
        if self.owners.as_ref().and_then(|owner| owner.writer.as_ref()).is_some() {
            let d = self.retirement.next_owner_demands::<JsonBorrowedWriteCursor>(true, &None, self.body)?;
            retired(cx, d, |effect| Ok(self.retirement.begin_granted(&mut self.owners.as_mut().ok_or_else(invalid)?.writer, effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default()))))?;
            return Ok(false);
        }
        if !self.writer_started && self.writer_index.is_none() && !self.entry_measured && !self.entry_skipped { return Ok(true); }
        let demand = fixed::<(bool, Option<usize>, bool, bool)>();
        self.unit(cx, admission, demand, |owner| {
            owner.writer_started = false;
            owner.writer_index = None;
            owner.entry_measured = false;
            owner.entry_skipped = false;
            Ok(receipt(demand))
        })
    }
    pub fn selected_entry(&self, index: usize) -> Option<&DslValue> {
        if !self.input_complete { return None; }
        let owner = self.owners.as_ref()?;
        let entries = self.entries()?;
        owner.selected.as_ref()?.contains(&index).then(|| entries.get(index)).flatten()
    }
    pub fn advance_entry(&mut self, index: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "structured contribution source was cancelled").into()); }
        if self.closing || self.selected_entry(index).is_none() { return Err(invalid().into()); }
        if cx.should_yield() { return Ok(false); }
        let mut admission = std::mem::take(&mut self.construction);
        let result = match self.resume_unit(cx, &mut admission) { Ok(true) => Ok(false), Ok(false) => self.advance_writer(cx, &mut admission, Some(index)), Err(error) => Err(error) };
        self.construction = admission;
        result
    }
    pub fn entry_text(&self) -> Option<&str> { self.owners.as_ref()?.text.as_deref() }
    pub fn completed_entries(&self) -> usize { self.owners.as_ref().and_then(|owner| owner.catalog.as_ref()).map_or(0, Vec::len) }
    pub fn catalog_entries(&self) -> Option<&[semio_framework_value::SharedUtf8]> {
        if !self.catalog_complete || self.unit_demand.is_some() { return None; }
        self.owners.as_ref()?.catalog.as_deref()
    }
    pub fn advance_catalog(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "structured contribution source was cancelled").into()); }
        if self.closing || self.entries().is_none() { return Err(invalid().into()); }
        if self.catalog_complete && self.unit_demand.is_none() { return Ok(true); }
        if cx.should_yield() { return Ok(false); }
        let mut admission = std::mem::take(&mut self.construction);
        let result = match self.resume_unit(cx, &mut admission) { Ok(true) => Ok(false), Ok(false) => self.advance_catalog_inner(cx, &mut admission), Err(error) => Err(error) };
        self.construction = admission;
        result
    }
    fn advance_catalog_inner(&mut self, cx: &mut StepContext<'_>, admission: &mut OriginalConstructionAdmission) -> Result<bool, OriginalTurnFailure> {
        if self.retire_writer {
            if self.retire_current_writer(cx, admission)? { self.retire_writer = false; }
            return Ok(false);
        }
        let count = self.owners.as_ref().and_then(|owner| owner.selected.as_ref()).ok_or_else(invalid)?.len().min(self.policy.maximum_modules.saturating_sub(self.policy.excluded_module_ids.len()));
        if !self.accepted_born {
            let capacity = count.checked_mul(size_of::<usize>()).ok_or_else(invalid)?;
            if capacity > self.allocation { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "structured accepted list exceeds admitted allocation").into()); }
            let demand = RetirementDemand { capacity_bytes: capacity, ..fixed::<Vec<usize>>() };
            let mut slot = self.owners.as_mut().ok_or_else(invalid)?.accepted.take();
            let result = built(cx, admission, &mut slot, construction(demand), || {
                let mut values = Vec::new(); values.try_reserve_exact(count).map_err(|_| invalid())?;
                let actual = values.capacity() * size_of::<usize>();
                Ok((values, RetainedCloneProgress { retained_capacity_bytes: actual, ..receipt(demand) }))
            });
            self.owners.as_mut().ok_or_else(invalid)?.accepted = slot; if result? { self.accepted_born = true; } return Ok(false);
        }
        if !self.catalog_born {
            let capacity = count.checked_mul(size_of::<semio_framework_value::SharedUtf8>()).ok_or_else(invalid)?;
            if capacity > self.allocation { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "structured catalog exceeds admitted allocation").into()); }
            let demand = RetirementDemand { capacity_bytes: capacity, ..fixed::<Vec<semio_framework_value::SharedUtf8>>() };
            let mut slot = self.owners.as_mut().ok_or_else(invalid)?.catalog.take();
            let result = built(cx, admission, &mut slot, construction(demand), || {
                let mut values = Vec::new(); values.try_reserve_exact(count).map_err(|_| invalid())?;
                let actual = values.capacity() * size_of::<semio_framework_value::SharedUtf8>();
                Ok((values, RetainedCloneProgress { retained_capacity_bytes: actual, ..receipt(demand) }))
            });
            self.owners.as_mut().ok_or_else(invalid)?.catalog = slot; if result? { self.catalog_born = true; } return Ok(false);
        }
        let owner = self.owners.as_ref().ok_or_else(invalid)?;
        let selected = owner.selected.as_ref().ok_or_else(invalid)?;
        let accepted = owner.accepted.as_ref().ok_or_else(invalid)?;
        if self.catalog_index >= selected.len() || self.policy.excluded_module_ids.len().checked_add(accepted.len()).is_none_or(|n| n >= self.policy.maximum_modules) {
            let demand = fixed::<Self>();
            if self.unit(cx, admission, demand, |owner| { owner.catalog_complete = true; Ok(receipt(demand)) })? { return Ok(true); }
            return Ok(false);
        }
        let index = selected[self.catalog_index];
        if !self.candidate_checked {
            let demand = fixed::<(usize, bool)>();
            self.unit(cx, admission, demand, |this| {
                let owner = this.owners.as_ref().ok_or_else(invalid)?;
                let Some(DslValue::Array(entries)) = owner.args.as_ref().and_then(|args| args.get("entries")) else { return Err(invalid()); };
                if this.policy.deduplicate_modules && !this.duplicate {
                    let Some(id) = module(&entries[index]) else { this.duplicate = true; this.candidate_checked = true; return Ok(receipt(demand)); };
                    if this.compare < this.policy.excluded_module_ids.len() { this.duplicate = this.policy.excluded_module_ids[this.compare] == id; this.compare += 1; return Ok(receipt(demand)); }
                    let offset = this.compare - this.policy.excluded_module_ids.len();
                    if let Some(previous) = owner.accepted.as_ref().ok_or_else(invalid)?.get(offset) { this.duplicate = module(&entries[*previous]) == Some(id); this.compare += 1; return Ok(receipt(demand)); }
                }
                this.candidate_checked = true; Ok(receipt(demand))
            })?;
            return Ok(false);
        }
        if self.duplicate {
            let demand = fixed::<(usize, usize, bool, bool)>();
            self.unit(cx, admission, demand, |owner| { owner.catalog_index += 1; owner.compare = 0; owner.duplicate = false; owner.candidate_checked = false; Ok(receipt(demand)) })?;
            return Ok(false);
        }
        if !self.shared_born {
            if self.owners.as_ref().and_then(|owner| owner.shared.as_ref()).is_none() && !self.advance_writer(cx, admission, Some(index))? { return Ok(false); }
            if self.entry_skipped {
                let demand = fixed::<(usize, usize, bool, bool)>();
                self.unit(cx, admission, demand, |owner| { owner.catalog_index += 1; owner.compare = 0; owner.candidate_checked = false; owner.retire_writer = true; Ok(receipt(demand)) })?;
                return Ok(false);
            }
            let demand = semio_framework_value::SharedUtf8::admission_demand();
            let (ceiling, _) = cx.original_turn_ceiling();
            if !funds(ceiling, demand) { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "shared contribution exceeds original turn capacity").into()); }
            let grant = cx.retained_grant();
            if !funds(grant, demand) { return Ok(false); }
            let Some((turn, _)) = cx.with_original_effect(grant, |_, effect| {
                let owner = self.owners.as_mut().expect("structured owner remains retained");
                semio_framework_value::SharedUtf8::receive_original(&mut owner.text, &mut owner.shared, effect)
            })? else { return Ok(false); };
            let turn = RetainedWorkOutcome { result: turn.result.map(RetainedCloneStep::Progress), work: turn.work };
            receive_original_receiving_work(cx, turn)?;
            self.shared_born = self.owners.as_ref().and_then(|owner| owner.shared.as_ref()).is_some();
            return Ok(false);
        }
        let demand = fixed::<(usize, semio_framework_value::SharedUtf8)>();
        self.unit(cx, admission, demand, |this| {
            let owner = this.owners.as_mut().ok_or_else(invalid)?;
            let extra = owner.shared.as_ref().ok_or_else(invalid)?.len().checked_sub(2).and_then(|n| n.checked_add(usize::from(this.output_bytes > 2))).ok_or_else(invalid)?;
            let output_bytes = this.output_bytes.checked_add(extra).ok_or_else(invalid)?;
            if owner.catalog.as_ref().ok_or_else(invalid)?.len() == owner.catalog.as_ref().ok_or_else(invalid)?.capacity() || owner.accepted.as_ref().ok_or_else(invalid)?.len() == owner.accepted.as_ref().ok_or_else(invalid)?.capacity() { return Err(invalid()); }
            let shared = owner.shared.take().ok_or_else(invalid)?;
            this.output_bytes = output_bytes;
            owner.catalog.as_mut().unwrap().push(shared);
            owner.accepted.as_mut().ok_or_else(invalid)?.push(index);
            this.catalog_index += 1; this.compare = 0; this.candidate_checked = false; this.retire_writer = true; this.shared_born = false;
            Ok(receipt(demand))
        })?;
        Ok(false)
    }
    pub fn take_catalog(&mut self, output: &mut Option<Vec<semio_framework_value::SharedUtf8>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if !self.catalog_complete || output.is_some() && !self.catalog_transferring { return Err(invalid().into()); }
        let demand = fixed::<(Option<Vec<semio_framework_value::SharedUtf8>>, Option<Vec<semio_framework_value::SharedUtf8>>)>() ;
        let mut done = self.owners.as_mut().ok_or_else(invalid)?.transfer_marker.take();
        let mut admission = std::mem::take(&mut self.construction);
        let result = built(cx, &mut admission, &mut done, construction(demand), || {
            if output.is_some() { return Err(invalid()); }
            *output = self.owners.as_mut().ok_or_else(invalid)?.catalog.take();
            self.catalog_transferring = true;
            Ok(((), receipt(demand)))
        });
        self.construction = admission;
        self.owners.as_mut().ok_or_else(invalid)?.transfer_marker = done;
        let settled = result?;
        if settled { self.owners.as_mut().ok_or_else(invalid)?.transfer_marker.take(); self.catalog_transferring = false; }
        Ok(settled)
    }
    pub fn close_demands(&self) -> Result<RetirementDemand, ValueError> {
        if !self.construction.terminal_is_empty() { return Ok(self.construction.close_demand()); }
        if !self.retirement.is_empty() { return self.retirement.demands(self.body); }
        if self.owners.is_some() { return self.retirement.next_owner_demands::<StructuredOwners>(true, &None, self.body); }
        Ok(Default::default())
    }
    /// ♻️ Returns all accepted ownership through the original paid retirement route.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?; self.closing = true;
        if !self.construction.terminal_is_empty() { unbuilt(cx, &mut self.construction)?; return Ok(false); }
        if !self.retirement.is_empty() { let body = self.body; retired_poll(cx, self.retirement.demands(body)?, |effect| self.retirement.step_granted(body, effect))?; return Ok(false); }
        if self.owners.is_some() { let d = self.close_demands()?; retired(cx, d, |effect| Ok(self.retirement.begin_granted(&mut self.owners, effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default()))))?; return Ok(false); }
        unbuilt(cx, &mut self.construction)
    }
    pub fn terminal_is_empty(&self) -> bool { self.owners.is_none() && self.retirement.is_empty() && self.construction.terminal_is_empty() }
    pub fn release_demands() -> RetirementDemand { RetirementDemand { release_bytes: size_of::<Self>(), ..fixed::<Option<Box<Self>>>() } }
}
impl Drop for StructuredContributionSource { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "structured contribution source requires paid retirement"); } }
}
