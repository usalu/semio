//! 📤️ Materializes a resolved worksheet address without a whole-path copy in one retained turn.

use super::{XlsxSnapshot, XlsxWorksheetAddress, worksheet_identity::WorksheetIdentityCursor};

/// 🚦️ Reports the progress and caller grants required to own the final worksheet address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetAddressOutputStatus {
    Progress,
    NeedCapacity(usize),
    NeedBudget(usize),
    NeedCopy(usize),
    Complete,
}

/// 📦️ Owns the final address while its fields are copied incrementally.
#[derive(Debug, Default)]
pub struct WorksheetAddressOutput {
    part_path: String,
    node_path: Vec<usize>,
    namespace_uri: String,
    local_name: String,
    revision: String,
    phase: u8,
}

impl WorksheetAddressOutput {
    /// 📏️ Reports the bytes retained by the owned address buffers.
    pub fn retained_bytes(&self) -> usize {
        self.part_path.capacity() + self.node_path.capacity() * std::mem::size_of::<usize>() + self.namespace_uri.capacity() + self.local_name.capacity() + self.revision.capacity()
    }

    /// 🧹️ Reports the next owned allocation released during cancellation.
    pub fn next_release_bytes(&self) -> usize {
        [self.part_path.capacity(), self.node_path.capacity() * std::mem::size_of::<usize>(), self.namespace_uri.capacity(), self.local_name.capacity(), self.revision.capacity()].into_iter().find(|&bytes| bytes > 0).unwrap_or(0)
    }

    /// 🗑️ Releases one owned allocation during cancellation.
    pub fn release_next(&mut self) -> usize {
        let bytes = self.next_release_bytes();
        if self.part_path.capacity() > 0 { self.part_path = String::new(); }
        else if self.node_path.capacity() > 0 { self.node_path = Vec::new(); }
        else if self.namespace_uri.capacity() > 0 { self.namespace_uri = String::new(); }
        else if self.local_name.capacity() > 0 { self.local_name = String::new(); }
        else if self.revision.capacity() > 0 { self.revision = String::new(); }
        bytes
    }

    /// 📐️ Quotes the extra bytes needed for the current capacity request.
    pub fn pending_capacity_bytes(&self, capacity: usize) -> usize {
        match self.phase {
            0 => capacity.saturating_sub(self.part_path.capacity()),
            1 => capacity.saturating_sub(self.node_path.capacity()).saturating_mul(std::mem::size_of::<usize>()),
            2 => capacity.saturating_sub(self.namespace_uri.capacity()),
            3 => capacity.saturating_sub(self.local_name.capacity()),
            4 => capacity.saturating_sub(self.revision.capacity()),
            _ => 0,
        }
    }

    /// 📏 Quotes only a first allocation for the active output field.
    pub fn fresh_capacity_demand(&self, capacity: usize) -> Option<usize> {
        let width = match self.phase {
            0 if self.part_path.capacity() == 0 => 1,
            1 if self.node_path.capacity() == 0 => std::mem::size_of::<usize>(),
            2 if self.namespace_uri.capacity() == 0 => 1,
            3 if self.local_name.capacity() == 0 => 1,
            4 if self.revision.capacity() == 0 => 1,
            _ => return None,
        };
        capacity.checked_mul(width).filter(|bytes| *bytes != 0)
    }

    /// 💾️ Admits capacity for the field currently requesting it.
    pub fn try_reserve_path(&mut self, capacity: usize) -> Result<(), std::collections::TryReserveError> {
        match self.phase {
            0 => self.part_path.try_reserve_exact(capacity.saturating_sub(self.part_path.len())),
            1 => self.node_path.try_reserve_exact(capacity.saturating_sub(self.node_path.len())),
            2 => self.namespace_uri.try_reserve_exact(capacity.saturating_sub(self.namespace_uri.len())),
            3 => self.local_name.try_reserve_exact(capacity.saturating_sub(self.local_name.len())),
            4 => self.revision.try_reserve_exact(capacity.saturating_sub(self.revision.len())),
            _ => Ok(()),
        }
    }

    /// 💿️ Supplies output capacity after the caller admits the requested storage.
    pub fn reserve_path(&mut self, capacity: usize) {
        self.try_reserve_path(capacity).expect("worksheet address output capacity");
    }

    /// ⏭️ Advances one semantic output step under the independent payload-copy grant.
    pub fn advance(&mut self, identity: &WorksheetIdentityCursor, snapshot: &XlsxSnapshot, worksheet_path: &[u8], work: usize, copy_bytes: usize) -> Result<(usize, usize, WorksheetAddressOutputStatus), &'static str> {
        use WorksheetAddressOutputStatus as S;
        if self.phase >= 5 { return Ok((0, 0, S::Complete)); }
        if work == 0 { return Ok((0, 0, S::NeedBudget(1))); }
        if self.phase == 1 {
            if self.node_path.capacity() == 0 { return Ok((0, 0, S::NeedCapacity(1))); }
            let index = identity.sheet_data_index().ok_or("sheetData missing")?;
            if index as u64 > super::MAX_SAFE_INTEGER { return Err("worksheet address nodePath is outside the canonical integer range"); }
            let bytes = std::mem::size_of::<usize>();
            if copy_bytes < bytes { return Ok((0, 0, S::NeedCopy(bytes))); }
            self.node_path.push(index);
            self.phase = 2;
            return Ok((1, bytes, S::Progress));
        }
        let (output, source, leading) = match self.phase {
            0 => { let (source, leading) = Self::source(identity, snapshot, worksheet_path)?; (&mut self.part_path, source, leading) }
            2 => (&mut self.namespace_uri, identity.worksheet_namespace(snapshot).ok_or("worksheet namespace missing")?, 0),
            3 => (&mut self.local_name, "sheetData", 0),
            4 => {
                if self.revision.capacity() < 16 { return Ok((0, 0, S::NeedCapacity(16))); }
                if copy_bytes == 0 { return Ok((0, 0, S::NeedCopy(1))); }
                let shift = (15 - self.revision.len()) * 4;
                let digit = (identity.revision().ok_or("worksheet revision missing")?.hash_value() >> shift) & 15;
                self.revision.push(b"0123456789abcdef"[digit as usize] as char);
                if self.revision.len() == 16 { self.phase = 5; return Ok((1, 1, S::Complete)); }
                return Ok((1, 1, S::Progress));
            }
            _ => return Err("worksheet address output phase changed"),
        };
        let required = leading.checked_add(source.len()).ok_or("worksheet path extent changed")?;
        if output.len() == required { self.phase += 1; return Ok((1, 0, S::Progress)); }
        if output.capacity() < required { return Ok((0, 0, S::NeedCapacity(required))); }
        let value = if output.len() < leading { '/' } else {
            source.get(output.len() - leading..).and_then(|remaining| remaining.chars().next()).ok_or("worksheet output text position changed")?
        };
        let bytes = value.len_utf8();
        if copy_bytes < bytes { return Ok((0, 0, S::NeedCopy(bytes))); }
        output.push(value);
        Ok((1, bytes, S::Progress))
    }

    /// 🧾️ Transfers the already owned fields into the completed address.
    pub fn finish(&mut self, identity: &WorksheetIdentityCursor, snapshot: &XlsxSnapshot, worksheet_path: &[u8]) -> Result<XlsxWorksheetAddress, &'static str> {
        let (path, leading) = Self::source(identity, snapshot, worksheet_path)?;
        if self.phase != 5 || self.part_path.len() != leading + path.len() { return Err("worksheet address output incomplete"); }
        self.phase = 6;
        Ok(XlsxWorksheetAddress {
            part_path: std::mem::take(&mut self.part_path),
            node_path: std::mem::take(&mut self.node_path),
            namespace_uri: std::mem::take(&mut self.namespace_uri),
            local_name: std::mem::take(&mut self.local_name),
            revision: std::mem::take(&mut self.revision),
        })
    }

    fn source<'a>(identity: &WorksheetIdentityCursor, snapshot: &'a XlsxSnapshot, worksheet_path: &[u8]) -> Result<(&'a str, usize), &'static str> {
        if identity.revision().is_none() { return Err("worksheet revision missing"); }
        let bytes = identity.worksheet_path(worksheet_path).ok_or("worksheet path missing")?;
        let path = &snapshot.xml_parts.get(identity.worksheet_part_index().ok_or("worksheet part missing")?).ok_or("worksheet part missing")?.path;
        let leading = bytes.len().checked_sub(path.len()).ok_or("worksheet path changed")?;
        Ok((path, leading))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capacity_quotes_and_release_cover_every_owned_field() {
        let mut output = WorksheetAddressOutput::default();
        for (phase, capacity, bytes) in [(0, 7, 7), (1, 1, std::mem::size_of::<usize>()), (2, 8, 8), (3, 9, 9), (4, 16, 16)] {
            output.phase = phase;
            assert_eq!(output.pending_capacity_bytes(capacity), bytes);
            assert_eq!(output.fresh_capacity_demand(capacity), Some(bytes));
            output.try_reserve_path(capacity).unwrap();
            assert_eq!(output.pending_capacity_bytes(capacity), 0);
            assert_eq!(output.fresh_capacity_demand(capacity), None);
        }
        let mut retained = output.retained_bytes();
        while retained > 0 {
            let next = output.next_release_bytes();
            assert!(next > 0);
            assert_eq!(output.release_next(), next);
            retained -= next;
            assert_eq!(output.retained_bytes(), retained);
        }
    }
}
