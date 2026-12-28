//! 🗂️ Paid construction of a worksheet relationship and package paths.

use super::blank_document::{fixed, funded, progress, pending, fault};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::OriginalSourceTurnIssuerIdentity};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{WorksheetRelationshipDialect, WORKSHEET_TARGET_STEM, WORKSHEET_TARGET_SUFFIX};
use semio_s_artifact_stdio_zip::opc::{OpcRelationship, OpcTargetMode};
use std::mem::size_of;

/// 📥 Original normalized UTF-8 parent bytes and allocated worksheet identities.
#[derive(Clone, Copy)]
pub struct WorksheetPartInput<'a> { pub workbook_parent: &'a [u8], pub part_ordinal: usize, pub relationship_ordinal: usize, pub relationship_dialect: WorksheetRelationshipDialect }

/// 🏗️ Owns staged relationship and path fields until paid transfer or cancellation.
pub struct WorksheetPartFieldsBuilder {
    issuer: OriginalSourceTurnIssuerIdentity, parent: (usize, usize), part: usize, relationship: usize, dialect: WorksheetRelationshipDialect,
    phase: u8, slot: usize, number: usize, part_digits: [u8; 20], part_start: usize, relation_digits: [u8; 20], relation_start: usize,
    strings: [Option<String>; 5], failed: bool, closing: bool,
}

impl WorksheetPartFieldsBuilder {
    /// 📏 Quotes fixed header admission and final return.
    pub fn custody_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>()) }

    /// 📥 Binds the stable parent byte source, identities and original issuer without allocating.
    pub fn receive(input: WorksheetPartInput<'_>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || input.part_ordinal == 0 || input.relationship_ordinal == 0 || input.workbook_parent.len().checked_add(WORKSHEET_TARGET_STEM.len() + WORKSHEET_TARGET_SUFFIX.len() + 21).is_none() { return Err(fault()); }
        let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(fault)?;
        let demand = Self::custody_demand(); if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        *output = Some(Self { issuer, parent: (input.workbook_parent.as_ptr() as usize, input.workbook_parent.len()), part: input.part_ordinal, relationship: input.relationship_ordinal, dialect: input.relationship_dialect, phase: 0, slot: 0, number: input.relationship_ordinal, part_digits: [0; 20], part_start: 20, relation_digits: [0; 20], relation_start: 20, strings: std::array::from_fn(|_| None), failed: false, closing: false });
        Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    fn check(&self, input: WorksheetPartInput<'_>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) || self.parent != (input.workbook_parent.as_ptr() as usize, input.workbook_parent.len()) || self.part != input.part_ordinal || self.relationship != input.relationship_ordinal || self.dialect != input.relationship_dialect { Err(fault()) } else { Ok(()) }
    }

    fn parts<'a>(&'a self, input: WorksheetPartInput<'a>, slot: usize) -> Result<[&'a [u8]; 3], ValueError> {
        Ok(match slot {
            0 => [b"rId", &self.relation_digits[self.relation_start..], b""],
            1 => [input.relationship_dialect.relationship_type().as_bytes(), b"", b""],
            2 => [WORKSHEET_TARGET_STEM.as_bytes(), &self.part_digits[self.part_start..], WORKSHEET_TARGET_SUFFIX.as_bytes()],
            3 => [input.workbook_parent, self.strings[2].as_ref().ok_or_else(fault)?.as_bytes(), b""],
            4 => [b"/", self.strings[3].as_ref().ok_or_else(fault)?.as_bytes(), b""],
            _ => return Err(fault()),
        })
    }

    fn length(&self, input: WorksheetPartInput<'_>, slot: usize) -> Result<usize, ValueError> {
        let parts = self.parts(input, slot)?;
        parts[0].len().checked_add(parts[1].len()).and_then(|n| n.checked_add(parts[2].len())).ok_or_else(fault)
    }

    fn character(&self, input: WorksheetPartInput<'_>, slot: usize, offset: usize) -> Result<char, ValueError> {
        let mut at = offset;
        for part in self.parts(input, slot)? {
            if at >= part.len() { at -= part.len(); continue; }
            let first = part[at];
            let width = match first { 0x00..=0x7f => 1, 0xc2..=0xdf => 2, 0xe0..=0xef => 3, 0xf0..=0xf4 => 4, _ => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "worksheet parent is not UTF-8")) };
            let end = at.checked_add(width).ok_or_else(fault)?;
            let bytes = part.get(at..end).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "worksheet parent is not UTF-8"))?;
            return std::str::from_utf8(bytes).ok().and_then(|text| text.chars().next()).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "worksheet parent is not UTF-8"));
        }
        Err(fault())
    }

    /// ✅ Reports when the three separately transferable fields have been staged.
    pub fn ready(&self) -> bool { self.phase == 3 && !self.failed && !self.closing }

    /// 📏 Quotes the next decimal digit, string allocation or UTF-8 scalar copy.
    pub fn demand(&self, input: WorksheetPartInput<'_>) -> Result<(RetirementDemand, u64), ValueError> {
        if self.failed || self.closing { return Err(fault()); }
        match self.phase {
            0 | 1 => Ok((fixed(2 * size_of::<usize>() + 2 * size_of::<u8>()), 1)),
            2 if self.strings[self.slot].is_none() => Ok((RetirementDemand { capacity_bytes: self.length(input, self.slot)?, ..fixed(size_of::<Option<String>>() + size_of::<bool>()) }, 1)),
            2 => Ok((fixed(size_of::<String>() + size_of::<usize>() + 4), 4)),
            3 => Ok((Self::finish_demand(), 1)),
            _ => Err(fault()),
        }
    }

    /// ⏭ Performs one paid decimal digit, allocation or bounded scalar copy.
    pub fn advance(&mut self, input: WorksheetPartInput<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check(input, effect)?;
        if self.ready() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let (demand, work) = self.demand(input)?;
        if self.phase == 2 && self.strings[self.slot].is_none() && effect.actual().is_some() { return Err(fault()); }
        if !funded(effect, demand, work)? || !effect.performed(work)? { return Ok(pending()); }
        if self.phase <= 1 {
            let (digits, start) = if self.phase == 0 { (&mut self.relation_digits, &mut self.relation_start) } else { (&mut self.part_digits, &mut self.part_start) };
            *start = start.checked_sub(1).ok_or_else(|| fault().with_retained_progress(progress(demand, 0)))?;
            digits[*start] = b'0' + (self.number % 10) as u8; self.number /= 10;
            if self.number == 0 { if self.phase == 0 { self.number = self.part; self.phase = 1; } else { self.phase = 2; } }
            return Ok(RetainedCloneStep::Progress(progress(demand, 0)));
        }
        if self.strings[self.slot].is_none() {
            *effect.actual() = Some(0); let mut value = String::new(); let result = value.try_reserve_exact(demand.capacity_bytes); let actual = value.capacity(); *effect.actual() = Some(actual); self.strings[self.slot] = Some(value);
            if result.is_err() || actual != demand.capacity_bytes { self.failed = true; return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "worksheet path allocation refused").with_retained_progress(progress(demand, actual))); }
            return Ok(RetainedCloneStep::Progress(progress(demand, actual)));
        }
        let offset = self.strings[self.slot].as_ref().ok_or_else(fault)?.len();
        let character = self.character(input, self.slot, offset).map_err(|error| error.with_retained_progress(progress(demand, 0)))?;
        let length = self.length(input, self.slot).map_err(|error| error.with_retained_progress(progress(demand, 0)))?;
        let output = self.strings[self.slot].as_mut().ok_or_else(fault)?;
        if output.capacity() - output.len() < character.len_utf8() { return Err(fault().with_retained_progress(progress(demand, 0))); }
        output.push(character);
        if output.len() == length { self.slot += 1; if self.slot == self.strings.len() { self.phase = 3; } }
        let mut actual = demand; actual.copy_bytes -= 4 - character.len_utf8();
        Ok(RetainedCloneStep::Progress(progress(actual, 0)))
    }

    /// 📏 Quotes transfer of one relationship containing its three staged strings.
    pub fn relationship_take_demand() -> RetirementDemand { fixed(2 * size_of::<Option<OpcRelationship>>() + 3 * size_of::<Option<String>>()) }
    /// 📏 Quotes transfer of either staged path string.
    pub fn path_take_demand() -> RetirementDemand { fixed(2 * size_of::<Option<String>>()) }
    /// 📏 Quotes return of the empty builder header.
    pub fn finish_demand() -> RetirementDemand { Self::custody_demand() }

    /// 🔗 Moves the internal worksheet relationship to an empty caller-owned slot.
    pub fn take_relationship(&mut self, input: WorksheetPartInput<'_>, output: &mut Option<OpcRelationship>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check(input, effect)?; if !self.ready() || output.is_some() || self.strings[..3].iter().any(Option::is_none) { return Err(fault()); }
        let demand = Self::relationship_take_demand(); if !funded(effect, demand, 4)? || !effect.performed(4)? { return Ok(pending()); }
        *output = Some(OpcRelationship { id: self.strings[0].take().expect("admitted relationship ID"), rel_type: self.strings[1].take().expect("admitted relationship type"), target: self.strings[2].take().expect("admitted target"), target_mode: OpcTargetMode::Internal });
        Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    fn take_path(&mut self, input: WorksheetPartInput<'_>, index: usize, output: &mut Option<String>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check(input, effect)?; if !self.ready() || output.is_some() || self.strings[index].is_none() { return Err(fault()); }
        let demand = Self::path_take_demand(); if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        *output = self.strings[index].take(); Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// 📂 Moves the resolved worksheet part path into an empty caller slot.
    pub fn take_part_path(&mut self, input: WorksheetPartInput<'_>, output: &mut Option<String>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> { self.take_path(input, 3, output, effect) }
    /// 📍 Moves the leading-slash content-type override path into an empty caller slot.
    pub fn take_override_path(&mut self, input: WorksheetPartInput<'_>, output: &mut Option<String>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> { self.take_path(input, 4, output, effect) }

    /// 📤 Returns the empty builder after all three outputs have moved to their callers.
    pub fn finish(owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let current = owner.as_ref().ok_or_else(fault)?; if !current.ready() || current.strings.iter().any(Option::is_some) || effect.work_source_turn().map(|turn| turn.issuer()) != Some(current.issuer) { return Err(fault()); }
        let demand = Self::finish_demand(); if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        *owner = None; Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// 🛑 Begins funded cancellation without dropping any resident owner.
    pub fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        if self.closing { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = fixed(size_of::<bool>()); if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        self.closing = true; Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// 📏 Quotes one resident string release or final header return.
    pub fn close_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.closing { return Err(fault()); }
        let release = self.strings.iter().rev().find_map(|value| value.as_ref().map(String::capacity)).unwrap_or(0);
        Ok((RetirementDemand { release_bytes: release, ..fixed(size_of::<Option<Self>>()) }, 1))
    }

    /// ♻ Releases at most one resident string per paid turn.
    pub fn close(owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let current = owner.as_mut().ok_or_else(fault)?; if effect.work_source_turn().map(|turn| turn.issuer()) != Some(current.issuer) { return Err(fault()); }
        let (demand, work) = current.close_demand()?; if !funded(effect, demand, work)? || !effect.performed(work)? { return Ok(pending()); }
        if let Some(value) = current.strings.iter_mut().rev().find(|value| value.is_some()) { drop(value.take()); }
        else { *owner = None; return Ok(RetainedCloneStep::Complete(progress(demand, 0))); }
        Ok(RetainedCloneStep::Progress(progress(demand, 0)))
    }
}

impl Drop for WorksheetPartFieldsBuilder {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.strings.iter().all(Option::is_none), "worksheet part fields require paid transfers or cancellation"); }
}
