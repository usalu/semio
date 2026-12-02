/// 🚪️ Separates worksheet output copy grants from lookup fuel.
pub enum WorksheetAddressFundedStatus {
    Cursor(WorksheetAddressStatus),
    NeedCopy(usize),
}

impl WorksheetAddressCursor {
    /// ⏭️ Advances one admitted worksheet output step or the preceding discovery cursor.
    pub fn advance_funded(
        &mut self, snapshot: &XlsxSnapshot, sheet: &str, work: usize, copy_bytes: usize,
    ) -> Result<(usize, usize, WorksheetAddressFundedStatus), String> {
        use worksheet_output::WorksheetOutputFunding as F;
        use WorksheetAddressFundedStatus::{Cursor, NeedCopy};
        use WorksheetAddressStatus as S;
        if self.closing || self.complete || !self.identity_complete
            || self.snapshot.is_some() && (self.duplicate.phase != 2 || !self.path_check.accepted())
        {
            return self.advance(snapshot, sheet, work).map(|(work, status)| (work, 0, Cursor(status)));
        }
        self.check_snapshot(snapshot)?;
        match self.output.next_funding(&self.identity, snapshot, &self.worksheet)? {
            F::Capacity(bytes) => return Ok((0, 0, Cursor(S::NeedOutputCapacity(bytes)))),
            F::Copy(bytes) if bytes > copy_bytes => return Ok((0, 0, NeedCopy(bytes))),
            _ => {}
        }
        if work == 0 { return Ok((0, 0, Cursor(S::NeedBudget(1)))); }
        let receipt = self.output.advance_funded(&self.identity, snapshot, &self.worksheet, work, copy_bytes)?;
        self.complete = receipt.complete;
        Ok((receipt.work, receipt.copied_bytes, Cursor(if self.complete { S::Complete } else { S::Progress })))
    }
}
