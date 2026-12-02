//! 📏️ One semantic worksheet-output step with an independent physical copy grant.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetOutputFunding {
    Work,
    Copy(usize),
    Capacity(usize),
    Complete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorksheetOutputReceipt {
    pub work: usize,
    pub copied_bytes: usize,
    pub complete: bool,
}

enum OutputAction {
    Capacity(usize),
    Character(char),
    Index(usize),
    NextField,
    Complete,
}

impl OutputAction {
    fn copy_bytes(&self) -> usize {
        match self {
            Self::Character(value) => value.len_utf8(),
            Self::Index(_) => std::mem::size_of::<usize>(),
            _ => 0,
        }
    }
}

impl WorksheetAddressOutput {
    /// 📐️ Quotes the next field operation without allocating or moving the output.
    pub fn next_funding(
        &self, identity: &WorksheetIdentityCursor, snapshot: &XlsxSnapshot, worksheet_path: &[u8],
    ) -> Result<WorksheetOutputFunding, &'static str> {
        Ok(match self.next_output_action(identity, snapshot, worksheet_path)? {
            OutputAction::Complete => WorksheetOutputFunding::Complete,
            OutputAction::Capacity(bytes) => WorksheetOutputFunding::Capacity(bytes),
            OutputAction::NextField => WorksheetOutputFunding::Work,
            action => WorksheetOutputFunding::Copy(action.copy_bytes()),
        })
    }

    /// ⏭️ Moves one scalar or index under the separate work and copy grants.
    pub fn advance_funded(
        &mut self, identity: &WorksheetIdentityCursor, snapshot: &XlsxSnapshot, worksheet_path: &[u8],
        work: usize, copy_bytes: usize,
    ) -> Result<WorksheetOutputReceipt, &'static str> {
        let action = self.next_output_action(identity, snapshot, worksheet_path)?;
        let mut receipt = WorksheetOutputReceipt { work: 0, copied_bytes: 0, complete: matches!(action, OutputAction::Complete) };
        if work == 0 || matches!(action, OutputAction::Complete | OutputAction::Capacity(_)) { return Ok(receipt); }
        let bytes = action.copy_bytes();
        if bytes > copy_bytes { return Ok(receipt); }
        match action {
            OutputAction::Character(value) => match self.phase {
                0 => self.part_path.push(value),
                2 => self.namespace_uri.push(value),
                3 => self.local_name.push(value),
                4 => {
                    self.revision.push(value);
                    if self.revision.len() == 16 { self.phase = 5; }
                }
                _ => return Err("worksheet output character phase changed"),
            },
            OutputAction::Index(value) => { self.node_path.push(value); self.phase = 2; }
            OutputAction::NextField => self.phase += 1,
            OutputAction::Capacity(_) | OutputAction::Complete => unreachable!("output action checked"),
        }
        receipt.work = 1;
        receipt.copied_bytes = bytes;
        receipt.complete = self.phase == 5;
        Ok(receipt)
    }

    fn next_output_action(
        &self, identity: &WorksheetIdentityCursor, snapshot: &XlsxSnapshot, worksheet_path: &[u8],
    ) -> Result<OutputAction, &'static str> {
        Ok(match self.phase {
            0 => {
                let (path, leading) = Self::source(identity, snapshot, worksheet_path)?;
                Self::text_action(&self.part_path, path, leading)?
            }
            1 => {
                if self.node_path.capacity() == 0 { OutputAction::Capacity(1) }
                else {
                    let index = identity.sheet_data_index().ok_or("sheetData missing")?;
                    if index as u64 > super::MAX_SAFE_INTEGER { return Err("worksheet address nodePath is outside the canonical integer range"); }
                    OutputAction::Index(index)
                }
            }
            2 => Self::text_action(&self.namespace_uri, identity.worksheet_namespace(snapshot).ok_or("worksheet namespace missing")?, 0)?,
            3 => Self::text_action(&self.local_name, "sheetData", 0)?,
            4 => {
                if self.revision.capacity() < 16 { OutputAction::Capacity(16) } else {
                    let shift = (15 - self.revision.len()) * 4;
                    let digit = (identity.revision().ok_or("worksheet revision missing")?.hash >> shift) & 15;
                    OutputAction::Character(b"0123456789abcdef"[digit as usize] as char)
                }
            }
            _ => OutputAction::Complete,
        })
    }

    fn text_action(output: &String, text: &str, leading: usize) -> Result<OutputAction, &'static str> {
        let required = leading.checked_add(text.len()).ok_or("worksheet path extent changed")?;
        if output.len() == required { return Ok(OutputAction::NextField); }
        if output.capacity() < required { return Ok(OutputAction::Capacity(required)); }
        if output.len() < leading { return Ok(OutputAction::Character('/')); }
        let value = text.get(output.len() - leading..).and_then(|remaining| remaining.chars().next())
            .ok_or("worksheet output text position changed")?;
        Ok(OutputAction::Character(value))
    }
}
