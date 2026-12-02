//! 🕳️ Resumable validation of the destination of a new array formula.

use super::{ArrayGroupCursor, ArrayGroupStatus, ArrayVacancy, OverlapStorage, OverlapStorageEffect, Rectangle, WorksheetInsertionProbe, XmlNode, merges::MergeOverlapCursor};
use super::super::{XLSX_MAX_COLUMN, XLSX_MAX_ROW};

/// 📐️ Validates an array rectangle before starting worksheet ownership discovery.
pub fn validate_array_creation_bounds((first_row, first_col, last_row, last_col): Rectangle) -> Result<(), &'static str> {
    if first_row == 0 || first_row > last_row || first_col > last_col || last_row > XLSX_MAX_ROW || last_col > XLSX_MAX_COLUMN { return Err("invalid array formula or rectangle"); }
    Ok(())
}

/// 🛡️ Checks merge, existing-array and physical cell ownership in the order required for creation.
pub struct ArrayCreationVacancyCursor {
    merges: MergeOverlapCursor,
    groups: ArrayGroupCursor,
    merges_validated: bool,
    dispatch_paid: bool,
    closing: bool,
    retiring: bool,
    complete: bool,
}

impl ArrayCreationVacancyCursor {
    /// 📐️ Starts a vacancy proof for the given validated target on one immutable worksheet.
    pub fn new(target: Rectangle) -> Self {
        Self {
            merges: MergeOverlapCursor::default(),
            groups: ArrayGroupCursor { vacancy: Some(ArrayVacancy { target, ..Default::default() }), ..Default::default() },
            merges_validated: false,
            dispatch_paid: false,
            closing: false,
            retiring: false,
            complete: false,
        }
    }

    /// ✅️ Reports completed validation while overlap storage retires.
    pub fn is_complete(&self) -> bool { self.complete }

    /// ⏭️ Advances the vacancy proof before any mutation or inverse can be constructed.
    pub fn advance(&mut self, root: &XmlNode, grant: usize) -> Result<(usize, ArrayGroupStatus), String> {
        use ArrayGroupStatus as S;
        if self.closing { return Err("array vacancy is closing".into()); }
        let vacancy = self.groups.vacancy.as_ref().expect("vacancy target initialized");
        if !self.merges_validated {
            if grant == 0 { return Ok((0, S::NeedBudget(1))); }
            let dispatch = if self.dispatch_paid { self.dispatch_paid = false; 0 } else { 1 };
            if grant == dispatch { self.dispatch_paid = true; return Ok((dispatch, S::Progress)); }
            let (work, done) = self.merges.advance(root, vacancy.target, grant - dispatch)?;
            if done {
                if self.merges.overlaps() { return Err("array rectangle overlaps merged cells".into()); }
                self.merges_validated = true;
            }
            return Ok((work + dispatch, S::Progress));
        }
        let (work, status) = self.groups.advance(root, grant)?;
        if status != S::Complete { return Ok((work, status)); }
        let vacancy = self.groups.vacancy.as_ref().expect("vacancy target initialized");
        if vacancy.existing_array { return Err("array rectangle overlaps an existing array formula".into()); }
        if vacancy.occupied { return Err("array rectangle contains an occupied cell".into()); }
        self.complete = true;
        Ok((work, status))
    }
    /// 📍️ Returns the first matching physical row after the complete vacancy proof.
    pub fn matching_row_index(&self) -> Result<Option<usize>, String> {
        if !self.complete { return Err("array vacancy scan is incomplete".into()); }
        Ok(self.groups.vacancy.as_ref().expect("vacancy target initialized").matching_row)
    }

    /// 📐️ Returns the first matching row and its retained insertion neighbors after successful validation.
    pub fn insertion_placement(&self) -> Result<(Option<usize>, WorksheetInsertionProbe), String> {
        if !self.complete { return Err("array vacancy scan is incomplete".into()); }
        let vacancy = self.groups.vacancy.as_ref().expect("vacancy target initialized");
        Ok((vacancy.matching_row, if vacancy.matching_row.is_some() { vacancy.cell_insertion } else { vacancy.row_insertion }))
    }

    /// 📍️ Returns the canonical sheetData location proven by the completed worksheet scan.
    pub fn sheet_data_index(&self, root: &XmlNode) -> Result<usize, String> { self.groups.sheet_data_index(root) }

    /// 📏️ Quotes the capacity, copy and release required for a pending storage request.
    pub fn storage_demand(&self, demand: OverlapStorage) -> OverlapStorageEffect { self.groups.overlap.storage_demand(demand) }

    /// 💾️ Admits a pending overlap allocation and reports its actual effects.
    pub fn reserve(&mut self, demand: OverlapStorage) -> Result<OverlapStorageEffect, &'static str> {
        if self.closing { return Err("array vacancy is closing"); }
        self.groups.reserve(demand)
    }

    /// 🛑️ Starts full retirement independently of ordinary overlap storage release.
    pub fn begin_retirement(&mut self) { self.closing = true; self.retiring = true; }

    /// 🚦️ Reports whether full retirement has started.
    pub fn is_retiring(&self) -> bool { self.retiring }

    /// 📨️ Transfers the held diagnostic for separately admitted framework retirement.
    pub fn take_retirement_diagnostic(&mut self) -> Option<String> {
        if !self.retiring { return None; }
        self.groups.failure.take()
    }

    /// ✅️ Reports that no heap allocation remains owned by this vacancy cursor.
    pub fn retirement_ready(&self) -> bool {
        self.retiring && self.groups.failure.is_none() && self.next_release_bytes() == 0
    }

    /// 📉️ Quotes the next allocation released during retirement.
    pub fn next_release_bytes(&self) -> usize { self.groups.overlap.next_release_bytes() }

    /// ♻️ Releases at most one granted overlap allocation and forbids resumed scanning.
    pub fn release_storage(&mut self, granted: usize) -> usize {
        self.closing = true;
        self.groups.overlap.release_storage(granted)
    }
}

/// 🔎️ Validates worksheet ownership before creating a new array formula.
pub fn validate_array_vacancy(root: &XmlNode, target: Rectangle) -> Result<(), String> {
    let mut cursor = ArrayCreationVacancyCursor::new(target);
    loop {
        match cursor.advance(root, usize::MAX)?.1 {
            ArrayGroupStatus::Complete => break,
            ArrayGroupStatus::NeedStorage(demand) => { cursor.reserve(demand)?; }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod retirement_tests {
    use super::*;

    #[test]
    fn vacancy_retirement_preserves_diagnostic_and_requires_full_storage_grants() {
        let mut cursor = ArrayCreationVacancyCursor::new((1, 0, 1, 0));
        cursor.reserve(OverlapStorage::Nodes(2)).unwrap();
        cursor.reserve(OverlapStorage::Expires(2)).unwrap();
        cursor.groups.failure = Some("held diagnostic".into());
        cursor.begin_retirement();
        assert!(!cursor.retirement_ready());
        assert!(cursor.reserve(OverlapStorage::Nodes(4)).is_err());
        let bytes = cursor.next_release_bytes();
        assert!(bytes > 0);
        assert_eq!(cursor.release_storage(bytes - 1), 0);
        assert_eq!(cursor.next_release_bytes(), bytes);
        assert_eq!(cursor.take_retirement_diagnostic().as_deref(), Some("held diagnostic"));
        assert!(!cursor.retirement_ready());
        while cursor.next_release_bytes() > 0 {
            let bytes = cursor.next_release_bytes();
            assert_eq!(cursor.release_storage(bytes), bytes);
        }
        assert!(cursor.retirement_ready());
        assert!(cursor.take_retirement_diagnostic().is_none());
    }
}
