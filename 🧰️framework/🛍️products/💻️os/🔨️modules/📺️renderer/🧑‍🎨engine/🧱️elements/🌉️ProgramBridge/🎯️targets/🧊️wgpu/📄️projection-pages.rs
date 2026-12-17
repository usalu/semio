//! 📄️ Bounded host-side ownership of one guest projection capture.

/// 🚦️ The next operation the host must perform on the original guest capture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectionNext { Poll, Read { offset: u64, maximum_bytes: u32 }, Acknowledge, Cancel, Closed }

/// 🪪️ Retains the exact capture identity until acknowledgement or cancellation closes it.
pub struct ProjectionPages {
    operation: u64,
    receipt: [u8; 32],
    limit: u64,
    page_size: u32,
    total: Option<u64>,
    offset: u64,
    next: ProjectionNext,
    closing: bool,
}

impl ProjectionPages {
    /// 🌱️ Binds the operation and receipt supplied at admission, with explicit total and page budgets.
    pub fn new(operation: u64, receipt: [u8; 32], limit: u64, page_size: u32) -> Result<Self, &'static str> {
        if operation == 0 || limit == 0 || page_size == 0 || u64::from(page_size) > limit { return Err("invalid projection authority"); }
        Ok(Self { operation, receipt, limit, page_size, total: None, offset: 0, next: ProjectionNext::Poll, closing: false })
    }

    /// 🧭️ Returns the next required guest operation.
    pub fn next(&self) -> ProjectionNext { self.next }

    /// 📊️ Admits a ready status only for the original operation and exact receipt.
    pub fn ready(&mut self, operation: u64, receipt: &[u8], total: u64) -> Result<(), &'static str> {
        if self.next != ProjectionNext::Poll || operation != self.operation || receipt != self.receipt || total > self.limit { return Err("projection status authority mismatch"); }
        self.total = Some(total);
        self.next = ProjectionNext::Read { offset: 0, maximum_bytes: self.page_size };
        Ok(())
    }

    /// 📥️ Validates one delivered page before its caller consumes or stores it.
    pub fn page(&mut self, operation: u64, offset: u64, length: usize, terminal: bool) -> Result<(), &'static str> {
        if self.next != (ProjectionNext::Read { offset, maximum_bytes: self.page_size }) || operation != self.operation || offset != self.offset || length > self.page_size as usize { return Err("projection page authority mismatch"); }
        let total = self.total.ok_or("projection is not ready")?;
        let end = offset.checked_add(length as u64).ok_or("projection page overflow")?;
        if end > total || terminal != (end == total) || (length == 0 && !terminal) { return Err("projection page length mismatch"); }
        self.offset = end;
        self.next = if terminal { ProjectionNext::Acknowledge } else { ProjectionNext::Read { offset: end, maximum_bytes: self.page_size } };
        Ok(())
    }

    /// ⏹️ Requests cancellation while the original guest capture remains open.
    pub fn cancel(&mut self) -> Result<(), &'static str> {
        if self.next == ProjectionNext::Closed || self.closing { return Err("projection cannot be cancelled"); }
        self.next = ProjectionNext::Cancel;
        Ok(())
    }

    /// 📤️ Reserves one close request until its matching guest response has settled.
    pub fn begin_close(&mut self, action: ProjectionNext) -> Result<(), &'static str> {
        if self.closing || self.next != action || !matches!(action, ProjectionNext::Acknowledge | ProjectionNext::Cancel) { return Err("projection close authority mismatch"); }
        self.closing = true;
        Ok(())
    }

    /// 🔁️ Allows retry only after the original close request is known to have been refused.
    pub fn close_refused(&mut self, operation: u64, action: ProjectionNext) -> Result<(), &'static str> {
        if operation != self.operation || self.next != action || !self.closing || !matches!(action, ProjectionNext::Acknowledge | ProjectionNext::Cancel) { return Err("projection close authority mismatch"); }
        self.closing = false;
        Ok(())
    }

    /// 🔒️ Closes ownership only after the matching guest acknowledgement or cancellation completes.
    pub fn closed(&mut self, operation: u64, action: ProjectionNext) -> Result<(), &'static str> {
        if operation != self.operation || self.next != action || !self.closing || !matches!(action, ProjectionNext::Acknowledge | ProjectionNext::Cancel) { return Err("projection close authority mismatch"); }
        self.next = ProjectionNext::Closed;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portable_page_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("projection-cases.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let mut pages = ProjectionPages::new(1, [7;32], 16, 4).unwrap();
            pages.ready(1, &[7;32], case["total"].as_u64().unwrap()).unwrap();
            let mut ok = true;
            for page in case["pages"].as_array().unwrap() {
                if pages.page(1, page["offset"].as_u64().unwrap(), page["length"].as_u64().unwrap() as usize, page["terminal"].as_bool().unwrap()).is_err() { ok = false; break; }
            }
            assert_eq!(ok, case["accepted"].as_bool().unwrap(), "{case}");
        }
    }

    #[test]
    fn identity_and_close_are_required() {
        let mut pages = ProjectionPages::new(1, [7;32], 16, 4).unwrap();
        assert!(pages.ready(2, &[7;32], 1).is_err());
        assert!(pages.ready(1, &[8;32], 1).is_err());
        pages.ready(1, &[7;32], 1).unwrap();
        pages.page(1, 0, 1, true).unwrap();
        assert!(pages.closed(2, ProjectionNext::Acknowledge).is_err());
        pages.cancel().unwrap();
        pages.begin_close(ProjectionNext::Cancel).unwrap();
        assert!(pages.cancel().is_err());
        assert!(pages.closed(1, ProjectionNext::Acknowledge).is_err());
        pages.closed(1, ProjectionNext::Cancel).unwrap();
        assert_eq!(pages.next(), ProjectionNext::Closed);
    }
}
