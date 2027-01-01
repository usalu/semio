//! 🧩️ Bounded rendering of typed diagnostic addresses and message parts.

use super::{RetainedDiagnosticTarget as Target, TextReadView, text::DiagnosticTextReader};
use semio_framework_replication_mutation::MUTATION_MESSAGE_ENTRY_BYTES;
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind, retained_clone::RetainedCloneProgress};
use std::fmt::{self, Write};
use std::mem::size_of;

pub const RETAINED_DIAGNOSTIC_PARTS: usize = 9;
pub const RETAINED_DIAGNOSTIC_NUMBER_BYTES: usize = 384;

#[derive(Clone, Copy)]
pub enum RetainedDiagnosticPart {
    Text(&'static str),
    Target(usize),
    Detail(usize),
    ListCount,
    TotalCount,
    ListJoined,
}
use RetainedDiagnosticPart as Part;

#[derive(Clone, Copy)]
pub(super) struct PartPlan {
    parts: [Part; RETAINED_DIAGNOSTIC_PARTS],
    len: usize,
}

impl PartPlan {
    pub(super) const fn new(parts: &[Part]) -> Self {
        let mut stored = [Part::Text(""); RETAINED_DIAGNOSTIC_PARTS];
        let mut index = 0;
        while index < parts.len() && index < stored.len() {
            stored[index] = parts[index];
            index += 1;
        }
        Self { parts: stored, len: parts.len() }
    }

    pub(super) fn validate(&self, slots: usize, list: bool) -> Result<(), ValueError> {
        if self.len > self.parts.len() {
            return Err(limit("semantic diagnostic has too many parts"));
        }
        if list && (0..slots).any(|slot| !self.entries().iter().any(|part| matches!(*part, Part::Detail(index) if index == slot))) {
            return Err(ValueError::invariant("semantic diagnostic with a target list has a slot that is no detail"));
        }
        for part in self.entries() {
            match *part {
                Part::Target(index) if index >= slots || list => return Err(ValueError::invariant("diagnostic target part has no address slot")),
                Part::Detail(index) if index >= slots => return Err(ValueError::invariant("diagnostic detail part has no source slot")),
                Part::ListCount | Part::TotalCount | Part::ListJoined if !list => return Err(ValueError::invariant("diagnostic list part has no original list")),
                _ => {}
            }
        }
        Ok(())
    }

    fn entries(&self) -> &[Part] { &self.parts[..self.len] }
    fn needs(&self, index: usize) -> bool {
        self.entries().iter().any(|part| matches!(*part, Part::Target(at) | Part::Detail(at) if at == index))
    }
    fn addresses(&self, index: usize) -> bool {
        self.entries().iter().any(|part| matches!(*part, Part::Target(at) if at == index))
    }
}

fn limit(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::OwnershipLimit, message) }

fn add_extent(current: usize, next: usize) -> Result<usize, ValueError> {
    current.checked_add(next).filter(|bytes| *bytes <= MUTATION_MESSAGE_ENTRY_BYTES)
        .ok_or_else(|| limit("semantic diagnostic text exceeds its owned row bound"))
}

#[derive(Clone, Copy)]
struct InlineNumber {
    bytes: [u8; RETAINED_DIAGNOSTIC_NUMBER_BYTES],
    len: usize,
}

impl InlineNumber {
    const fn new() -> Self { Self { bytes: [0; RETAINED_DIAGNOSTIC_NUMBER_BYTES], len: 0 } }

    fn format(&mut self, value: impl fmt::Display) -> Result<(), ValueError> {
        self.len = 0;
        write!(self, "{value}").map_err(|_| limit("semantic diagnostic number exceeds its text bound"))
    }

    fn view(&self) -> TextReadView<'_> {
        TextReadView::from_str(std::str::from_utf8(&self.bytes[..self.len]).expect("formatted diagnostic number"))
    }
}

impl Write for InlineNumber {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        let end = self.len.checked_add(value.len()).filter(|end| *end <= self.bytes.len()).ok_or(fmt::Error)?;
        self.bytes[self.len..end].copy_from_slice(value.as_bytes());
        self.len = end;
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SourceIdentity {
    Text(semio_framework_value_paged_text::paged_text::TextReadIdentity),
    Original((u64, usize, usize, usize)),
    Unsigned((u64, usize, usize, usize)),
    Number(u64),
}

fn target_identity(target: Target<'_>) -> SourceIdentity {
    match target {
        Target::Text(view) => SourceIdentity::Text(view.identity()),
        Target::Literal(text) => SourceIdentity::Text(TextReadView::from_str(text).identity()),
        Target::Original(source) => SourceIdentity::Original(source.reference_identity()),
        Target::Unsigned(source) => SourceIdentity::Unsigned(source.reference_identity()),
        Target::Number(value) => SourceIdentity::Number(value.to_bits()),
    }
}

#[derive(Clone, Copy)]
struct SourceSlot {
    identity: Option<SourceIdentity>,
    number: InlineNumber,
    len: usize,
}

impl SourceSlot {
    const fn new() -> Self { Self { identity: None, number: InlineNumber::new(), len: 0 } }

    fn capture(&mut self, target: Target<'_>) -> Result<(), ValueError> {
        match target {
            Target::Number(value) => self.number.format(value)?,
            Target::Unsigned(source) => self.number.format(*source.get())?,
            _ => {}
        }
        self.identity = Some(target_identity(target));
        self.len = self.view(target)?.len();
        Ok(())
    }

    fn view<'a>(&'a self, target: Target<'a>) -> Result<TextReadView<'a>, ValueError> {
        if self.identity != Some(target_identity(target)) {
            return Err(ValueError::invariant("semantic diagnostic source changed"));
        }
        Ok(match target {
            Target::Text(value) => value,
            Target::Literal(value) => TextReadView::from_str(value),
            Target::Original(source) => TextReadView::from_str(source.get()),
            Target::Unsigned(_) | Target::Number(_) => self.number.view(),
        })
    }
}

#[derive(Clone, Copy)]
enum Stage {
    Sources(usize),
    ListLength(usize),
    PartsLength(usize),
    ReserveAddress,
    ReserveTarget(usize),
    ReadTarget(usize),
    PublishTarget(usize),
    ReserveMessage,
    Message { part: usize, row: usize, separator: bool },
    Ready,
}

pub(super) struct PartsProgress<const N: usize> {
    stage: Stage,
    sources: [SourceSlot; N],
    list: bool,
    list_bytes: usize,
    list_count: InlineNumber,
    total_count: InlineNumber,
    target_count: usize,
    message_bytes: usize,
    reader: DiagnosticTextReader,
}

impl<const N: usize> Default for PartsProgress<N> {
    fn default() -> Self {
        Self {
            stage: Stage::Sources(0),
            sources: [SourceSlot::new(); N],
            list: false,
            list_bytes: 0,
            list_count: InlineNumber::new(),
            total_count: InlineNumber::new(),
            target_count: 0,
            message_bytes: 0,
            reader: DiagnosticTextReader::default(),
        }
    }
}

pub(super) struct PartsStorage<'a> {
    pub(super) address: &'a mut Option<Vec<String>>,
    pub(super) current: &'a mut Option<String>,
    pub(super) message: &'a mut Option<String>,
}

impl<const N: usize> PartsProgress<N> {
    pub(super) fn start_list(&mut self, count: usize, total: usize) -> Result<(), ValueError> {
        self.list_count.format(count)?;
        self.total_count.format(total)?;
        self.list = true;
        Ok(())
    }

    pub(super) fn list_copy_demand() -> usize {
        size_of::<InlineNumber>() * 2 + size_of::<bool>()
    }

    fn text_len(&self, part: Part) -> usize {
        match part {
            Part::Text(text) => text.len(),
            Part::Target(index) | Part::Detail(index) => self.sources[index].len,
            Part::ListCount => self.list_count.len,
            Part::TotalCount => self.total_count.len,
            Part::ListJoined => self.list_bytes,
        }
    }

    fn message_view<'a>(part: Part, row: usize, separator: bool, targets: &[Target<'a>; N], address: &'a [String], sources: &'a [SourceSlot; N], counts: [&'a InlineNumber; 2]) -> Result<TextReadView<'a>, ValueError> {
        Ok(match part {
            Part::Text(text) => TextReadView::from_str(text),
            Part::Target(at) | Part::Detail(at) => sources[at].view(targets[at])?,
            Part::ListCount => counts[0].view(),
            Part::TotalCount => counts[1].view(),
            Part::ListJoined if separator => TextReadView::from_str(", "),
            Part::ListJoined => TextReadView::from_str(address.get(row).ok_or_else(|| ValueError::invariant("diagnostic joined list row missing"))?),
        })
    }

    pub(super) fn quote(&self, plan: &PartPlan, targets: [Target<'_>; N], address: &[String], body: usize, maximum: u64) -> Result<(RetirementDemand, u64), ValueError> {
        if maximum == 0 { return Ok((RetirementDemand::default(), 0)); }
        let mut demand = RetirementDemand { copy_bytes: size_of::<Stage>(), depth: 1, ..Default::default() };
        let mut work = 1;
        match self.stage {
            Stage::Sources(index) if index < N && plan.needs(index) => {
                demand.copy_bytes += size_of::<SourceSlot>();
                work = if matches!(targets[index], Target::Number(_) | Target::Unsigned(_)) { 1024 } else { 8 };
            }
            Stage::ListLength(index) if index < address.len() => {
                let item = add_extent(address[index].len(), usize::from(index != 0) * 2)?;
                add_extent(self.list_bytes, item)?;
            }
            Stage::PartsLength(index) if index < plan.len => {
                add_extent(self.message_bytes, self.text_len(plan.parts[index]))?;
            }
            Stage::ReserveAddress if !self.list => {
                demand.capacity_bytes = self.target_count.checked_mul(size_of::<String>()).ok_or_else(|| limit("diagnostic address layout overflow"))?;
                demand.copy_bytes += size_of::<Vec<String>>();
            }
            Stage::ReserveTarget(index) if index < N && plan.addresses(index) => {
                demand.capacity_bytes = self.sources[index].view(targets[index])?.len();
                if demand.capacity_bytes > MUTATION_MESSAGE_ENTRY_BYTES {
                    return Err(limit("diagnostic target exceeds its owned row bound"));
                }
                demand.copy_bytes += size_of::<String>();
            }
            Stage::ReadTarget(index) => {
                let (read, units) = self.reader.quote(self.sources[index].view(targets[index])?, body, maximum.saturating_sub(1))?;
                if units == 0 { return Ok((RetirementDemand::default(), 0)); }
                demand.copy_bytes += read.copy_bytes;
                work += units;
            }
            Stage::PublishTarget(_) => demand.copy_bytes += size_of::<String>(),
            Stage::ReserveMessage => {
                demand.capacity_bytes = self.message_bytes;
                demand.copy_bytes += size_of::<String>();
            }
            Stage::Message { part, row, separator } if part < plan.len && !(matches!(plan.parts[part], Part::ListJoined) && address.is_empty()) => {
                let view = Self::message_view(plan.parts[part], row, separator, &targets, address, &self.sources, [&self.list_count, &self.total_count])?;
                let (read, units) = self.reader.quote(view, body, maximum.saturating_sub(1))?;
                if units == 0 { return Ok((RetirementDemand::default(), 0)); }
                demand.copy_bytes += read.copy_bytes;
                work += units;
            }
            Stage::Ready => return Ok((RetirementDemand::default(), 0)),
            _ => {}
        }
        Ok(if work <= maximum { (demand, work) } else { (RetirementDemand::default(), 0) })
    }

    pub(super) fn advance(&mut self, plan: &PartPlan, targets: [Target<'_>; N], storage: PartsStorage<'_>, body: usize, maximum: u64, quote: RetirementDemand, quoted_work: u64) -> Result<(RetainedCloneProgress, u128, bool), ValueError> {
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: quote.copy_bytes, ..Default::default() };
        let mut work = quoted_work;
        match self.stage {
            Stage::Sources(index) if index < N => {
                if plan.needs(index) {
                    self.sources[index].capture(targets[index])?;
                    self.target_count += usize::from(plan.addresses(index));
                }
                self.stage = Stage::Sources(index + 1);
            }
            Stage::Sources(_) => self.stage = Stage::ListLength(0),
            Stage::ListLength(index) => {
                if let Some(row) = storage.address.as_ref().and_then(|rows| rows.get(index)) {
                    self.list_bytes = add_extent(self.list_bytes, add_extent(row.len(), usize::from(index != 0) * 2)?)?;
                    self.stage = Stage::ListLength(index + 1);
                } else {
                    self.stage = Stage::PartsLength(0);
                }
            }
            Stage::PartsLength(index) if index < plan.len => {
                self.message_bytes = add_extent(self.message_bytes, self.text_len(plan.parts[index]))?;
                self.stage = Stage::PartsLength(index + 1);
            }
            Stage::PartsLength(_) => self.stage = Stage::ReserveAddress,
            Stage::ReserveAddress => {
                if !self.list {
                    let mut address = Vec::new();
                    address.try_reserve_exact(self.target_count).map_err(|_| limit("diagnostic target allocation refused"))?;
                    progress.retained_capacity_bytes = address.capacity() * size_of::<String>();
                    *storage.address = Some(address);
                }
                self.stage = Stage::ReserveTarget(0);
            }
            Stage::ReserveTarget(index) if index < N => {
                if plan.addresses(index) {
                    let mut target = String::new();
                    target.try_reserve_exact(quote.capacity_bytes).map_err(|_| limit("diagnostic target allocation refused"))?;
                    progress.retained_capacity_bytes = target.capacity();
                    *storage.current = Some(target);
                    self.reader.reset();
                    self.stage = Stage::ReadTarget(index);
                } else {
                    self.stage = Stage::ReserveTarget(index + 1);
                }
            }
            Stage::ReserveTarget(_) => self.stage = Stage::ReserveMessage,
            Stage::ReadTarget(index) => {
                let view = self.sources[index].view(targets[index])?;
                let output = storage.current.as_mut().ok_or_else(|| ValueError::invariant("diagnostic target output missing"))?;
                let (_, window_work) = self.reader.quote(view, body, maximum.saturating_sub(1))?;
                let step = self.reader.append(view, body, maximum.saturating_sub(1), output)?;
                let window = usize::try_from(window_work.saturating_sub(1)).map_err(|_| limit("diagnostic source window overflow"))?;
                let unused = window.checked_sub(step.copied).ok_or_else(|| ValueError::invariant("diagnostic text reader exceeded its quoted window"))?;
                progress.copied_bytes = progress.copied_bytes.checked_sub(unused).ok_or_else(|| ValueError::invariant("diagnostic reader exceeded its quote"))?;
                work = step.work + 1;
                if step.finished { self.stage = Stage::PublishTarget(index); }
            }
            Stage::PublishTarget(index) => {
                let address = storage.address.as_mut().ok_or_else(|| ValueError::invariant("diagnostic address missing"))?;
                if address.len() == address.capacity() {
                    return Err(ValueError::invariant("diagnostic target exceeds admitted address"));
                }
                address.push(storage.current.take().ok_or_else(|| ValueError::invariant("diagnostic target output missing"))?);
                self.stage = Stage::ReserveTarget(index + 1);
            }
            Stage::ReserveMessage => {
                let mut message = String::new();
                message.try_reserve_exact(quote.capacity_bytes).map_err(|_| limit("diagnostic message allocation refused"))?;
                progress.retained_capacity_bytes = message.capacity();
                *storage.message = Some(message);
                self.reader.reset();
                self.stage = Stage::Message { part: 0, row: 0, separator: false };
            }
            Stage::Message { part, row, separator } if part < plan.len => {
                let selected = plan.parts[part];
                let address = storage.address.as_deref().ok_or_else(|| ValueError::invariant("diagnostic address missing"))?;
                let joined = matches!(selected, Part::ListJoined);
                if joined && address.is_empty() {
                    self.stage = Stage::Message { part: part + 1, row: 0, separator: false };
                    return Ok((progress, 1, false));
                }
                let view = Self::message_view(selected, row, separator, &targets, address, &self.sources, [&self.list_count, &self.total_count])?;
                let output = storage.message.as_mut().ok_or_else(|| ValueError::invariant("diagnostic message output missing"))?;
                let (_, window_work) = self.reader.quote(view, body, maximum.saturating_sub(1))?;
                let step = self.reader.append(view, body, maximum.saturating_sub(1), output)?;
                let window = usize::try_from(window_work.saturating_sub(1)).map_err(|_| limit("diagnostic source window overflow"))?;
                let unused = window.checked_sub(step.copied).ok_or_else(|| ValueError::invariant("diagnostic text reader exceeded its quoted window"))?;
                progress.copied_bytes = progress.copied_bytes.checked_sub(unused).ok_or_else(|| ValueError::invariant("diagnostic reader exceeded its quote"))?;
                work = step.work + 1;
                if step.finished {
                    self.reader.reset();
                    self.stage = if joined && separator {
                        Stage::Message { part, row, separator: false }
                    } else if joined && row + 1 < address.len() {
                        Stage::Message { part, row: row + 1, separator: true }
                    } else {
                        Stage::Message { part: part + 1, row: 0, separator: false }
                    };
                }
            }
            Stage::Message { .. } => self.stage = Stage::Ready,
            Stage::Ready => return Ok((RetainedCloneProgress::default(), 0, true)),
        }
        Ok((progress, u128::from(work), matches!(self.stage, Stage::Ready)))
    }
}
