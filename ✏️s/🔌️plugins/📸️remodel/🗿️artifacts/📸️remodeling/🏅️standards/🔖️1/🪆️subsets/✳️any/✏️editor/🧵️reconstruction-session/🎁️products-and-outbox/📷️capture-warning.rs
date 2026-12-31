//! 📷️ Funded, resumable frame-warning formatting from the owned exact capture.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::guidance::{FRAME_BLURRED, FRAME_UNREADABLE, FRAME_UNPLACED};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCapture;
use std::mem::size_of;

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn fixed(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }
fn receipt(d: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() } }
const COPY_HEADER: usize = 2 * size_of::<usize>() + size_of::<u8>();

/// 🏷️ The supported exact-capture warning kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureWarningKind { Blurred, Unreadable, Unplaced }
semio_framework_value::artifact_retire_leaf!(CaptureWarningKind);
impl CaptureWarningKind {
    fn text(self) -> &'static str { match self { Self::Blurred => FRAME_BLURRED, Self::Unreadable => FRAME_UNREADABLE, Self::Unplaced => FRAME_UNPLACED } }
}

#[derive(Clone, Copy)]
struct Decimal { bytes: [u8; 20], start: usize }
semio_framework_value::artifact_retire_leaf!(Decimal);
impl Decimal {
    fn new(mut value: u64) -> Self {
        let mut result = Self { bytes: [0; 20], start: 20 };
        loop { result.start -= 1; result.bytes[result.start] = b'0' + (value % 10) as u8; value /= 10; if value == 0 { return result; } }
    }
    fn text(&self) -> &str { std::str::from_utf8(&self.bytes[self.start..]).expect("decimal is ASCII") }
}

/// 🧳️ Owns the exact capture and the partial warning until paid handoff or retirement.
#[derive(semio_framework_value::RetireOwned)]
pub struct CaptureWarning {
    kind: CaptureWarningKind,
    capture: Option<CameraCapture>,
    output: Option<String>,
    length: Decimal,
    frame: Decimal,
    total: usize,
    stage: u8,
    offset: usize,
}
impl CaptureWarning {
    /// 📏️ Quotes the moved capture and resident formatter.
    pub fn admit_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>() + size_of::<Option<CameraCapture>>()) }
    pub const fn admit_work_demand() -> u64 { 32 }
    /// 📥️ Moves the exact capture and computes decimal identities under admitted work.
    pub fn admit(kind: CaptureWarningKind, capture: &mut Option<CameraCapture>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if capture.is_none() || output.is_some() { return Err(invalid("warning admission places changed")); }
            let d = Self::admit_demand();
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < Self::admit_work_demand() { return Ok(None); }
            let source = capture.as_ref().unwrap();
            let length = Decimal::new(u64::try_from(source.stream_id.len()).map_err(|_| invalid("warning stream length overflow"))?);
            let frame = Decimal::new(u64::from(source.frame_index));
            let total = kind.text().len().checked_add(4).and_then(|n| n.checked_add(length.text().len())).and_then(|n| n.checked_add(source.stream_id.len())).and_then(|n| n.checked_add(frame.text().len())).and_then(|n| n.checked_add(source.asset_id.len())).filter(|n| *n <= isize::MAX as usize).ok_or_else(|| invalid("warning extent overflow"))?;
            if !effect.performed(Self::admit_work_demand())? { return Err(invalid("warning admission lost work")); }
            *output = Some(Self { kind, capture: capture.take(), output: None, length, frame, total, stage: 0, offset: 0 });
            Ok(Some(receipt(d)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("warning admission receipt") }
    }
    fn part(&self) -> Result<&str, ValueError> {
        let capture = self.capture.as_ref().ok_or_else(|| invalid("warning capture is absent"))?;
        match self.stage {
            1 => Ok(self.kind.text()), 2 | 4 | 6 | 8 => Ok(":"), 3 => Ok(self.length.text()), 5 => Ok(&capture.stream_id), 7 => Ok(self.frame.text()), 9 => Ok(&capture.asset_id),
            _ => Err(invalid("warning copy phase changed")),
        }
    }
    fn chunk(&self, body: usize, maximum: u64) -> Result<usize, ValueError> {
        let rest = self.part()?.get(self.offset..).ok_or_else(|| invalid("warning copied prefix changed"))?;
        let mut count = rest.len().min(body.saturating_sub(COPY_HEADER)).min(usize::try_from(maximum).unwrap_or(usize::MAX));
        while !rest.is_char_boundary(count) { count -= 1; }
        Ok(if count == 0 { rest.chars().next().map_or(0, char::len_utf8) } else { count })
    }
    /// 📏️ Quotes the next capacity birth or bounded UTF-8 copy.
    pub fn next_demand(&self, body: usize, maximum: u64) -> Result<(RetirementDemand, u64), ValueError> {
        if self.stage == 0 { return Ok((RetirementDemand { copy_bytes: size_of::<Option<String>>() + size_of::<u8>(), capacity_bytes: self.total, depth: 1, ..Default::default() }, 1)); }
        if self.stage == 10 { return Ok((RetirementDemand::default(), 0)); }
        if self.stage > 10 { return Err(invalid("warning was already handed off")); }
        let count = self.chunk(body, maximum)?;
        Ok((fixed(COPY_HEADER.checked_add(count).ok_or_else(|| invalid("warning quote overflow"))?), count.max(1) as u64))
    }
    /// ⏱️ Reserves once or copies one UTF-8-aligned chunk under the actual grant.
    pub fn step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<(bool, RetainedCloneProgress)> {
        let before = effect.performed_boundary();
        let result = (|| {
            if self.output_ready() { return Ok((true, RetainedCloneProgress::default())); }
            let (d, work) = self.next_demand(body, effect.remaining_work_units()?)?;
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < work { return Ok((false, RetainedCloneProgress::default())); }
            if self.stage == 0 {
                if self.output.is_some() || effect.actual().is_some() { return Err(invalid("warning allocation place changed")); }
            } else {
                let count = d.copy_bytes.checked_sub(COPY_HEADER).ok_or_else(|| invalid("warning quote changed"))?;
                let end = self.offset.checked_add(count).ok_or_else(|| invalid("warning chunk extent overflow"))?;
                self.part()?.get(self.offset..end).ok_or_else(|| invalid("warning chunk is not UTF-8 aligned"))?;
                let buffer = self.output.as_ref().ok_or_else(|| invalid("warning buffer is absent"))?;
                if buffer.capacity().saturating_sub(buffer.len()) < count { return Err(invalid("warning capacity changed")); }
            }
            if !effect.performed(work)? { return Err(invalid("warning step lost work")); }
            if self.stage == 0 {
                self.output = Some(String::new());
                if self.total > 0 {
                    *effect.actual() = Some(0);
                    self.output.as_mut().unwrap().try_reserve_exact(self.total).map_err(|_| invalid("warning allocation failed").with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<String>>(), ..Default::default() }))?;
                    *effect.actual() = Some(self.output.as_ref().unwrap().capacity());
                }
                let capacity = self.output.as_ref().unwrap().capacity();
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() };
                if capacity > d.capacity_bytes { return Err(invalid("warning allocator exceeded capacity quote").with_retained_progress(progress)); }
                self.stage = 1;
                return Ok((false, progress));
            }
            let count = d.copy_bytes - COPY_HEADER;
            let Self { kind, capture, output, length, frame, stage, offset, .. } = self;
            let capture = capture.as_ref().expect("preflight capture");
            let part = match *stage { 1 => kind.text(), 2 | 4 | 6 | 8 => ":", 3 => length.text(), 5 => &capture.stream_id, 7 => frame.text(), 9 => &capture.asset_id, _ => unreachable!("preflight phase") };
            let slice = &part[*offset..*offset + count];
            let buffer = output.as_mut().expect("preflight buffer");
            buffer.push_str(slice);
            *offset += count;
            if *offset == part.len() { *offset = 0; *stage += 1; }
            Ok((*stage == 10, receipt(d)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("warning step receipt") }
    }
    /// ✅️ The complete warning and exact capture are ready for a paid transfer.
    pub fn output_ready(&self) -> bool { self.stage == 10 && self.output.is_some() && self.capture.is_some() }
    pub fn take_demand() -> RetirementDemand { fixed(2 * size_of::<Option<String>>() + 2 * size_of::<Option<CameraCapture>>() + size_of::<u8>()) }
    pub const fn take_work_demand() -> u64 { 1 }
    /// 📤️ Transfers both owned values without copying their payloads.
    pub fn take(&mut self, warning: &mut Option<String>, capture: &mut Option<CameraCapture>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if !self.output_ready() || warning.is_some() || capture.is_some() { return Err(invalid("warning handoff places changed")); }
            let d = Self::take_demand();
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid("warning handoff lost work")); }
            *warning = self.output.take();
            *capture = self.capture.take();
            self.stage = 11;
            Ok(Some(receipt(d)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("warning handoff receipt") }
    }
}
