//! 🏷️ Funded construction of one workbook sheet entry.

use super::blank_document::{fixed, funded, progress, pending, fault};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::OriginalSourceTurnIssuerIdentity};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{authored_worksheet_relationship_attributes_for_prefix, WorksheetRelationshipDialect};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
use std::mem::size_of;

/// 📥 Original proven sheet names and allocated workbook identities.
#[derive(Clone, Copy)]
pub struct SheetEntryInput<'a> { pub sheet_prefix: &'a str, pub sheet_name: &'a str, pub sheet_id: u32, pub relationship_ordinal: usize, pub relationship_dialect: WorksheetRelationshipDialect }

/// 🏗️ Owns the partially constructed sheet entry until paid handoff or cancellation.
pub struct SheetEntryBuilder {
    issuer: OriginalSourceTurnIssuerIdentity, prefix: (usize, usize), name: (usize, usize), sheet_id: u32, ordinal: usize, dialect: WorksheetRelationshipDialect,
    phase: u8, slot: usize, number: usize, sheet_digits: [u8; 20], sheet_start: usize, relation_digits: [u8; 20], relation_start: usize,
    strings: [Option<String>; 9], attrs: Option<Vec<XmlAttr>>, failed: bool, closing: bool,
}

impl SheetEntryBuilder {
    /// 📏 Quotes fixed header admission and final cancellation handback.
    pub fn custody_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>()) }

    /// 📥 Binds the original issuer and immutable input aliases without allocating.
    pub fn receive(input: SheetEntryInput<'_>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || input.sheet_id == 0 || input.relationship_ordinal == 0 || input.sheet_name.is_empty() || input.sheet_prefix.len().checked_add(6).is_none() { return Err(fault()); }
        let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(fault)?;
        let demand = Self::custody_demand();
        if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        *output = Some(Self { issuer, prefix: (input.sheet_prefix.as_ptr() as usize, input.sheet_prefix.len()), name: (input.sheet_name.as_ptr() as usize, input.sheet_name.len()), sheet_id: input.sheet_id, ordinal: input.relationship_ordinal, dialect: input.relationship_dialect, phase: 0, slot: 0, number: input.sheet_id as usize, sheet_digits: [0; 20], sheet_start: 20, relation_digits: [0; 20], relation_start: 20, strings: std::array::from_fn(|_| None), attrs: None, failed: false, closing: false });
        Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    fn check(&self, input: SheetEntryInput<'_>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) || self.prefix != (input.sheet_prefix.as_ptr() as usize, input.sheet_prefix.len()) || self.name != (input.sheet_name.as_ptr() as usize, input.sheet_name.len()) || self.sheet_id != input.sheet_id || self.ordinal != input.relationship_ordinal || self.dialect != input.relationship_dialect { Err(fault()) } else { Ok(()) }
    }

    fn segment<'a>(&'a self, input: SheetEntryInput<'a>, slot: usize) -> Result<(&'a str, &'a str, &'a str), ValueError> {
        let (declaration, id) = authored_worksheet_relationship_attributes_for_prefix(input.sheet_prefix);
        Ok(match slot {
            0 => (input.sheet_prefix, if input.sheet_prefix.is_empty() { "" } else { ":" }, "sheet"),
            1 => ("name", "", ""), 2 => (input.sheet_name, "", ""), 3 => ("sheetId", "", ""),
            5 => (declaration, "", ""), 6 => (input.relationship_dialect.namespace(), "", ""), 7 => (id, "", ""), _ => return Err(fault()),
        })
    }

    fn length(&self, input: SheetEntryInput<'_>, slot: usize) -> Result<usize, ValueError> {
        if slot == 4 { return Ok(self.sheet_digits.len() - self.sheet_start); }
        if slot == 8 { return Ok(3 + self.relation_digits.len() - self.relation_start); }
        let (a, b, c) = self.segment(input, slot)?;
        a.len().checked_add(b.len()).and_then(|n| n.checked_add(c.len())).ok_or_else(fault)
    }

    fn character(&self, input: SheetEntryInput<'_>, slot: usize, offset: usize) -> Result<char, ValueError> {
        if slot == 4 { return self.sheet_digits.get(self.sheet_start + offset).copied().map(char::from).ok_or_else(fault); }
        if slot == 8 {
            return if offset < 3 { Ok(char::from(b"rId"[offset])) } else { self.relation_digits.get(self.relation_start + offset - 3).copied().map(char::from).ok_or_else(fault) };
        }
        let parts = self.segment(input, slot)?;
        let mut at = offset;
        for part in [parts.0, parts.1, parts.2] {
            if at < part.len() { return part.get(at..).and_then(|s| s.chars().next()).ok_or_else(fault); }
            at -= part.len();
        }
        Err(fault())
    }

    /// ✅ Reports when the entry can be moved to its next paid owner.
    pub fn ready(&self) -> bool { self.phase == 4 && !self.failed && !self.closing }

    /// 📏 Quotes the next digit, allocation, UTF-8 scalar, or final transfer.
    pub fn demand(&self, input: SheetEntryInput<'_>) -> Result<(RetirementDemand, u64), ValueError> {
        if self.failed || self.closing { return Err(fault()); }
        match self.phase {
            0 | 1 => Ok((fixed(2 * size_of::<usize>() + size_of::<u8>() * 2), 1)),
            2 if self.strings[self.slot].is_none() => Ok((RetirementDemand { capacity_bytes: self.length(input, self.slot)?, ..fixed(size_of::<Option<String>>() + size_of::<bool>()) }, 1)),
            2 => Ok((fixed(size_of::<String>() + size_of::<usize>() + 4), 4)),
            3 => Ok((RetirementDemand { capacity_bytes: 4 * size_of::<XmlAttr>(), ..fixed(size_of::<Option<Vec<XmlAttr>>>() + size_of::<u8>()) }, 1)),
            4 => Ok((Self::take_demand(), 6)),
            _ => Err(fault()),
        }
    }

    /// ⏭ Performs one paid decimal digit, allocation, or UTF-8 scalar copy.
    pub fn advance(&mut self, input: SheetEntryInput<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check(input, effect)?;
        if self.ready() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let (demand, work) = self.demand(input)?;
        let allocating = (self.phase == 2 && self.strings[self.slot].is_none()) || self.phase == 3;
        if allocating && effect.actual().is_some() { return Err(fault()); }
        if !funded(effect, demand, work)? || !effect.performed(work)? { return Ok(pending()); }
        if self.phase <= 1 {
            let (digits, start) = if self.phase == 0 { (&mut self.sheet_digits, &mut self.sheet_start) } else { (&mut self.relation_digits, &mut self.relation_start) };
            *start = start.checked_sub(1).ok_or_else(|| fault().with_retained_progress(progress(demand, 0)))?;
            digits[*start] = b'0' + (self.number % 10) as u8; self.number /= 10;
            if self.number == 0 { if self.phase == 0 { self.number = self.ordinal; self.phase = 1; } else { self.phase = 2; } }
            return Ok(RetainedCloneStep::Progress(progress(demand, 0)));
        }
        if self.phase == 2 {
            if self.strings[self.slot].is_none() {
                *effect.actual() = Some(0); let mut value = String::new(); let result = value.try_reserve_exact(demand.capacity_bytes); let actual = value.capacity(); *effect.actual() = Some(actual); self.strings[self.slot] = Some(value);
                if result.is_err() || actual < demand.capacity_bytes || actual > demand.capacity_bytes { self.failed = true; return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "sheet entry text allocation refused").with_retained_progress(progress(demand, actual))); }
                return Ok(RetainedCloneStep::Progress(progress(demand, actual)));
            }
            let offset = self.strings[self.slot].as_ref().ok_or_else(fault)?.len();
            let character = self.character(input, self.slot, offset).map_err(|e| e.with_retained_progress(progress(demand, 0)))?;
            if self.slot == 0 && offset < input.sheet_prefix.len() && character == ':' { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "sheet element prefix is invalid").with_retained_progress(progress(demand, 0))); }
            let length = self.length(input, self.slot).map_err(|e| e.with_retained_progress(progress(demand, 0)))?;
            let output = self.strings[self.slot].as_mut().ok_or_else(fault)?;
            if output.capacity() - output.len() < character.len_utf8() { return Err(fault().with_retained_progress(progress(demand, 0))); }
            output.push(character);
            if output.len() == length { self.slot += 1; if self.slot == self.strings.len() { self.phase = 3; } }
            let mut actual = demand; actual.copy_bytes -= 4 - character.len_utf8();
            return Ok(RetainedCloneStep::Progress(progress(actual, 0)));
        }
        *effect.actual() = Some(0); let mut attrs = Vec::<XmlAttr>::new(); let result = attrs.try_reserve_exact(4); let actual = attrs.capacity() * size_of::<XmlAttr>(); *effect.actual() = Some(actual); self.attrs = Some(attrs);
        if result.is_err() || actual != demand.capacity_bytes { self.failed = true; return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "sheet entry attribute allocation refused").with_retained_progress(progress(demand, actual))); }
        self.phase = 4;
        Ok(RetainedCloneStep::Progress(progress(demand, actual)))
    }

    /// 📏 Quotes the fixed entry transfer to its caller-owned slot.
    pub fn take_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>() + 2 * size_of::<Option<XmlNode>>() + size_of::<XmlNode>() + 4 * size_of::<XmlAttr>()) }

    /// 📤 Moves the complete authored sheet entry without allocating.
    pub fn take(owner: &mut Option<Self>, input: SheetEntryInput<'_>, output: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let current = owner.as_ref().ok_or_else(fault)?; current.check(input, effect)?;
        if !current.ready() || output.is_some() || current.strings.iter().any(Option::is_none) || current.attrs.as_ref().is_none_or(|attrs| !attrs.is_empty() || attrs.capacity() < 4) { return Err(fault()); }
        let demand = Self::take_demand();
        if !funded(effect, demand, 6)? || !effect.performed(6)? { return Ok(pending()); }
        let mut current = owner.take().expect("checked sheet entry"); let mut attrs = current.attrs.take().expect("admitted attributes");
        for i in [1, 3, 5, 7] { attrs.push(XmlAttr { name: current.strings[i].take().expect("admitted attribute name"), value: current.strings[i + 1].take().expect("admitted attribute value") }); }
        *output = Some(XmlNode::Element { name: current.strings[0].take().expect("admitted sheet name"), attrs, children: Vec::new() });
        Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// 🛑 Begins funded cancellation without dropping any staged allocation.
    pub fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        if self.closing { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = fixed(size_of::<bool>()); if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        self.closing = true; Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// 📏 Quotes one retained allocation release or final header handback.
    pub fn close_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.closing { return Err(fault()); }
        let release = if let Some(attrs) = self.attrs.as_ref() { Some(attrs.capacity() * size_of::<XmlAttr>()) } else { self.strings.iter().rev().find_map(|value| value.as_ref().map(String::capacity)) };
        Ok((RetirementDemand { release_bytes: release.unwrap_or(0), ..fixed(size_of::<Option<Self>>()) }, 1))
    }

    /// ♻ Releases at most one resident allocation per paid turn.
    pub fn close(owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let current = owner.as_mut().ok_or_else(fault)?;
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(current.issuer) { return Err(fault()); }
        let (demand, work) = current.close_demand()?; if !funded(effect, demand, work)? || !effect.performed(work)? { return Ok(pending()); }
        if current.attrs.is_some() { drop(current.attrs.take()); }
        else if let Some(value) = current.strings.iter_mut().rev().find(|value| value.is_some()) { drop(value.take()); }
        else { *owner = None; return Ok(RetainedCloneStep::Complete(progress(demand, 0))); }
        Ok(RetainedCloneStep::Progress(progress(demand, 0)))
    }
}

impl Drop for SheetEntryBuilder {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.strings.iter().all(Option::is_none) && self.attrs.is_none(), "sheet entry builder requires paid publication or cancellation"); }
}
