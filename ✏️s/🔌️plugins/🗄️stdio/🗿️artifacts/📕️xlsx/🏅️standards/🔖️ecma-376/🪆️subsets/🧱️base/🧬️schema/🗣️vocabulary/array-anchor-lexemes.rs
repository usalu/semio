//! 🔤 Bounded coordinate text and original XML prefix for uncached array anchors.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};
use std::{io::{Cursor, Write}, mem::size_of};
use super::{XLSX_MAX_COLUMN, XLSX_MAX_ROW, column_letter_in, qualified_names::WorksheetQualifiedNameCursor};

const REFERENCE_BYTES: usize = 10;
const RANGE_BYTES: usize = 2 * REFERENCE_BYTES + 1;

/// 📐 Owns the anchor reference and array range in fixed inline ASCII storage.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ArrayAnchorCoordinates {
    buffer: [u8; RANGE_BYTES],
    first: usize,
    end: usize,
}

impl ArrayAnchorCoordinates {
    /// 🔢 Formats two already bounded SpreadsheetML addresses without heap storage.
    pub fn new(first_row: u32, first_col: u32, last_row: u32, last_col: u32) -> Result<Self, &'static str> {
        if first_row == 0 || first_row > last_row || last_row > XLSX_MAX_ROW || first_col > last_col || last_col > XLSX_MAX_COLUMN {
            return Err("invalid array anchor coordinates");
        }
        let mut buffer = [0; RANGE_BYTES];
        let mut output = Cursor::new(&mut buffer[..]);
        let mut letters = [0; 7];
        write!(output, "{}{first_row}", column_letter_in(first_col, &mut letters)).map_err(|_| "array reference exceeded its storage")?;
        let first = output.position() as usize;
        if (first_row, first_col) != (last_row, last_col) {
            write!(output, ":{}{last_row}", column_letter_in(last_col, &mut letters)).map_err(|_| "array range exceeded its storage")?;
        }
        let end = output.position() as usize;
        Ok(Self { buffer, first, end })
    }

    /// 📍 Borrows the first cell's canonical A1 coordinate.
    pub fn reference(&self) -> &str { std::str::from_utf8(&self.buffer[..self.first]).expect("ASCII coordinate") }

    pub(super) fn decimal_row(&self) -> &str {
        self.reference().trim_start_matches(|character: char| character.is_ascii_uppercase())
    }

    /// 🧮 Borrows the canonical array range, using one coordinate for a singleton.
    pub fn range(&self) -> &str { std::str::from_utf8(&self.buffer[..self.end]).expect("ASCII range") }
}

/// 🏷 Finds the exact reborrowed worksheet parent's prefix one granted byte at a time.
pub struct ArrayAnchorNameCursor {
    parent: (usize, usize),
    scan: WorksheetQualifiedNameCursor,
}

impl ArrayAnchorNameCursor {
    /// 🌱 Records the original name allocation for comparisons across turns.
    pub fn new(parent: &str) -> Self {
        Self { parent: (parent.as_ptr() as usize, parent.len()), scan: WorksheetQualifiedNameCursor::default() }
    }

    pub(super) fn matches_parent(&self, parent: &str) -> bool { self.parent == (parent.as_ptr() as usize, parent.len()) }

    /// 📏 Quotes the fixed cursor state updated by one byte step.
    pub fn step_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<WorksheetQualifiedNameCursor>(), depth: 1, ..Default::default() }
    }

    /// ⏭ Inspects one byte under the work and retained copy grant.
    pub fn advance(&mut self, parent: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if !self.matches_parent(parent) { return Err(ValueError::invariant("array XML parent allocation changed")); }
        if self.scan.parts(parent).is_some() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = Self::step_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        let (_, complete) = self.scan.advance(parent, 1);
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        Ok(if complete { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }

    /// 🧷 Lends the prefix only after confirming the original row or sheetData name.
    pub fn prefix<'a>(&self, parent: &'a str) -> Option<&'a str> {
        if !self.matches_parent(parent) { return None; }
        let (prefix, local) = self.scan.parts(parent)?;
        (matches!(local, "row" | "sheetData") && (!prefix.is_empty() || self.scan.is_unprefixed())).then_some(prefix)
    }
}

/// 🧷 XML element names authored by one uncached array anchor.
#[derive(Clone, Copy)]
pub enum ArrayAnchorXmlName { Cell, Formula, Row }

impl ArrayAnchorXmlName {
    pub(super) fn parts(self, prefix: &str) -> [&str; 3] {
        [prefix, if prefix.is_empty() { "" } else { ":" }, self.local()]
    }

    fn local(self) -> &'static str {
        match self { Self::Cell => "c", Self::Formula => "f", Self::Row => "row" }
    }
}

/// 🔤 Builds one owned XML text field under exact allocation, byte-copy and retirement grants.
pub(super) struct ArrayAnchorText {
    length: usize,
    buffer: Option<String>,
    terminal: bool,
    failed: bool,
}

impl ArrayAnchorText {
    pub(super) fn new(parts: [&str; 3]) -> Result<Self, ValueError> {
        let length = parts[0].len().checked_add(parts[1].len()).and_then(|length| length.checked_add(parts[2].len()))
            .filter(|&length| length != 0).ok_or_else(|| ValueError::invariant("invalid array XML text length"))?;
        Ok(Self { length, buffer: None, terminal: false, failed: false })
    }

    /// 📏 Quotes either the initial allocation or the next UTF-8 scalar.
    pub fn demand(&self, parts: [&str; 3]) -> Option<RetirementDemand> {
        if self.terminal || self.failed { return None; }
        let (copy_bytes, capacity_bytes) = match &self.buffer {
            None => (size_of::<Option<String>>() + size_of::<bool>(), self.length),
            Some(value) => (size_of::<String>() + Self::scalar(parts, value.len())?.len_utf8(), 0),
        };
        Some(RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() })
    }

    /// ⏭ Allocates one empty field or copies one original Unicode scalar into prepaid storage.
    pub fn advance(&mut self, parts: [&str; 3], effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.terminal || self.failed { return Err(ValueError::invariant("array XML text requires its live owner")); }
        let Some(demand) = self.demand(parts) else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        let grant = effect.grant();
        if self.buffer.is_none() && effect.actual().is_some() {
            return Err(ValueError::invariant("array XML text allocation marker is occupied"));
        }
        if !retained_clone_grant_admits(grant, demand) || !effect.performed(1)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if let Some(value) = self.buffer.as_ref() {
            let scalar = Self::scalar(parts, value.len()).ok_or_else(|| ValueError::invariant("array XML text scalar is absent"))?;
            let value = self.buffer.as_mut().expect("checked XML text buffer");
            value.push(scalar);
            return Ok(if value.len() == self.length { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) });
        }
        *effect.actual() = Some(0);
        let mut value = String::new();
        if value.try_reserve_exact(self.length).is_err() {
            self.failed = true;
            return Err(ValueError::invariant("array XML text allocation failed").with_retained_progress(progress));
        }
        let actual = value.capacity();
        *effect.actual() = Some(actual);
        progress.retained_capacity_bytes = actual;
        self.buffer = Some(value);
        if actual < self.length || actual > grant.maximum_capacity_bytes {
            self.failed = true;
            return Err(ValueError::invariant("array XML text allocation differed from its grant").with_retained_progress(progress));
        }
        Ok(RetainedCloneStep::Progress(progress))
    }

    /// 📤 Quotes transfer of the finished string without copying its payload.
    pub fn transfer_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<String>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// 🫴 Moves the exact allocated field to its caller's empty resident slot.
    pub fn take(&mut self, output: &mut Option<String>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.terminal || self.failed || output.is_some() || self.buffer.as_ref().is_none_or(|value| value.len() != self.length) {
            return Err(ValueError::invariant("array XML text is not ready to transfer"));
        }
        let demand = Self::transfer_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        *output = self.buffer.take();
        self.terminal = true;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    pub(super) fn is_terminal(&self) -> bool { self.terminal }

    /// 📉 Quotes retirement of the exact unfinished allocation.
    pub fn close_demand(&self) -> RetirementDemand {
        if self.terminal { return RetirementDemand::default(); }
        RetirementDemand {
            copy_bytes: size_of::<Option<String>>() + size_of::<bool>(),
            release_bytes: self.buffer.as_ref().map_or(0, String::capacity), depth: 1, ..Default::default()
        }
    }

    /// ♻️ Returns the owned capacity to the original caller without reading the XML source again.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.terminal { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = self.close_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        drop(self.buffer.take());
        self.terminal = true;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
            copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default()
        }))
    }

    fn scalar(parts: [&str; 3], mut offset: usize) -> Option<char> {
        for part in parts {
            if offset < part.len() { return part.get(offset..)?.chars().next(); }
            offset -= part.len();
        }
        None
    }
}

impl Drop for ArrayAnchorText {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.buffer.is_none(), "array XML text requires paid retirement or transfer");
    }
}
