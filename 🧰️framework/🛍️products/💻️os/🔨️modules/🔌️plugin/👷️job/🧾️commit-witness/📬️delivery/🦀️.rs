//! 📬️ Exact operation-owned witness page and acknowledgement cursor.
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
use std::mem::size_of;

/// 🪪️ The complete authenticated typed-result page token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WitnessPageToken { pub receiver: u32, pub operation: u64, pub generation: u64, pub sequence: u32, pub attempt: u8 }
/// 📃️ One frozen boundary or the unique witness terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WitnessNextPage { Fragment { index: u8, offset: usize, length: u16 }, Terminal }
/// 🏁️ The terminal decision frozen before its witness page is sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WitnessTerminalOutcome { Complete, Cancelled, Fault }
#[derive(Clone, Copy)]
struct Pending { token: WitnessPageToken, page: WitnessNextPage, acknowledged: bool }
#[derive(Clone, Copy)]
struct Receipt { token: WitnessPageToken, request_id: u64, settled: bool }
/// 🧷️ Keeps the original receiver, operation birth and exact page ACK together.
pub struct WitnessDeliveryCursor { receiver: u32, operation: u64, birth_generation: u64, source: usize, count: usize, index: usize, offset: usize, pending: Option<Pending>, receipt: Option<Receipt>, decision: Option<WitnessTerminalOutcome>, delivered: bool, closed: bool }
fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, "witness delivery lost its exact original owner or frozen page plan") }
fn funded(grant: RetainedCloneGrant, bytes: usize) -> bool { grant.maximum_items > 0 && grant.maximum_depth > 0 && grant.maximum_copy_bytes >= bytes }
impl WitnessDeliveryCursor {
    /// 🌱️ Binds immutable page boundaries to one admitted receiver and operation birth.
    pub fn new(receiver: u32, operation: u64, birth_generation: u64, pages: &[u16]) -> Option<Self> {
        if pages.len() > 256 || pages.iter().any(|length| *length == 0 || *length > 4000) { return None; }
        Some(Self::from_validated(receiver, operation, birth_generation, pages))
    }
    pub(crate) fn from_validated(receiver: u32, operation: u64, birth_generation: u64, pages: &[u16]) -> Self {
        Self { receiver, operation, birth_generation, source: pages.as_ptr() as usize, count: pages.len(), index: 0, offset: 0, pending: None, receipt: None, decision: None, delivered: false, closed: false }
    }
    /// 🪪️ The generation captured at action admission, never the later Store generation.
    pub fn birth_generation(&self) -> u64 { self.birth_generation }
    fn validate(&self, pages: &[u16]) -> Result<(), ValueError> { if self.source != pages.as_ptr() as usize || self.count != pages.len() { Err(invalid()) } else { Ok(()) } }
    /// 🔭️ Selects the next page without advancing or allocating.
    pub fn next(&self, pages: &[u16]) -> Result<Option<WitnessNextPage>, ValueError> {
        self.validate(pages)?;
        if self.closed || self.delivered || self.pending.is_some() { return Ok(None); }
        Ok(Some(if self.index == self.count { WitnessNextPage::Terminal } else { WitnessNextPage::Fragment { index: self.index as u8, offset: self.offset, length: pages[self.index] } }))
    }
    /// 📏️ Quotes exact token custody and its prepaid acknowledgement.
    pub fn reservation_demands(&self) -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes: size_of::<Option<Pending>>() + size_of::<Option<WitnessTerminalOutcome>>(), depth: 1, ..Default::default() } }
    /// 🎟️ Prepays one exact token and its later acknowledgement scalar.
    pub fn reserve(&mut self, pages: &[u16], token: WitnessPageToken, terminal: Option<WitnessTerminalOutcome>, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, ValueError> {
        if token.receiver != self.receiver || token.operation != self.operation { return Err(invalid()); }
        let Some(page) = self.next(pages)? else { return Err(invalid()); };
        if matches!(page, WitnessNextPage::Terminal) != terminal.is_some() { return Err(invalid()); }
        let copy = self.reservation_demands().copy_bytes;
        if !funded(grant, copy) { return Ok(RetainedCloneStep::Progress(Default::default())); }
        self.pending = Some(Pending { token, page, acknowledged: false });
        if terminal.is_some() { self.decision = terminal; }
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
    }
    /// ✅️ Records only the exact outstanding token; reservation prepaid this scalar.
    pub fn acknowledge(&mut self, token: WitnessPageToken) -> bool {
        let Some(pending) = self.pending.as_mut() else { return false; };
        if self.closed || pending.acknowledged || pending.token != token { return false; }
        pending.acknowledged = true; true
    }
    /// 📏️ Quotes exact request custody before consuming its page acknowledgement.
    pub fn receipt_admission_demands(&self) -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes: size_of::<Option<Receipt>>(), depth: 1, ..Default::default() } }
    /// 🎟️ Reserves one exact request before the mounted owner applies its acknowledgement.
    pub fn request_receipt(&mut self, token: WitnessPageToken, birth: u64, request_id: u64, grant: RetainedCloneGrant) -> Result<RetainedCloneStep, ValueError> {
        if self.closed || self.birth_generation != birth || request_id == 0 || self.receipt.is_some() || !self.pending.is_some_and(|pending| pending.token == token && !pending.acknowledged) { return Err(invalid()); }
        let copy = self.receipt_admission_demands().copy_bytes;
        if !funded(grant, copy) { return Ok(RetainedCloneStep::Progress(Default::default())); }
        self.receipt = Some(Receipt { token, request_id, settled: false });
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
    }
    /// 🔎️ Reports only the exact admitted receipt and its paid settlement frontier.
    pub fn receipt_settled(&self, token: WitnessPageToken, birth: u64, request_id: u64) -> Option<bool> {
        if self.birth_generation != birth { return None }
        self.receipt.filter(|receipt| receipt.token == token && receipt.request_id == request_id).map(|receipt| receipt.settled)
    }
    /// 📏️ Quotes the scalar custody retired by an exact settled receipt.
    pub fn receipt_retirement_demands(&self) -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes: size_of::<Option<Receipt>>(), depth: 1, ..Default::default() } }
    /// ♻️ Releases an exact settled receipt under its own paid turn.
    pub fn retire_receipt(&mut self, token: WitnessPageToken, birth: u64, request_id: u64, grant: RetainedCloneGrant) -> RetainedCloneStep {
        if self.receipt_settled(token, birth, request_id) != Some(true) { return RetainedCloneStep::Progress(Default::default()) }
        let copy = self.receipt_retirement_demands().copy_bytes;
        if !funded(grant, copy) { return RetainedCloneStep::Progress(Default::default()) }
        self.receipt = None;
        RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })
    }
    /// 🧾️ Reports the exact page whose ACK awaits paid settlement.
    pub fn acknowledgement_pending(&self) -> bool { self.pending.is_some_and(|pending| pending.acknowledged) }
    /// 📏️ Quotes the paid acknowledgement settlement.
    pub fn settlement_demands(&self) -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes: size_of::<Option<Pending>>() + 2 * size_of::<usize>() + size_of::<bool>() + if self.receipt.is_some() { size_of::<bool>() } else { 0 }, depth: 1, ..Default::default() } }
    /// 🪜️ Advances only after the accepted page has completed paid backing retirement.
    pub fn settle(&mut self, pages: &[u16], grant: RetainedCloneGrant) -> Result<RetainedCloneStep, ValueError> {
        self.validate(pages)?;
        let Some(pending) = self.pending else { return Err(invalid()); };
        if !pending.acknowledged { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let copy = self.settlement_demands().copy_bytes;
        if !funded(grant, copy) { return Ok(RetainedCloneStep::Progress(Default::default())); }
        match pending.page { WitnessNextPage::Fragment { length, .. } => { self.offset += usize::from(length); self.index += 1; }, WitnessNextPage::Terminal => self.delivered = true }
        if let Some(receipt) = self.receipt.as_mut().filter(|receipt| receipt.token == pending.token) { receipt.settled = true; }
        self.pending = None;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
    }
    /// 🏁️ Lends the terminal decision after its paid reservation.
    pub fn terminal_decision(&self) -> Option<WitnessTerminalOutcome> { self.decision }
    /// 📏️ Quotes the paid invalidation of the exact outstanding token.
    pub fn retirement_demands(&self) -> semio_framework_value::RetirementDemand { if self.closed { Default::default() } else { semio_framework_value::RetirementDemand { copy_bytes: size_of::<Option<Pending>>() + size_of::<Option<Receipt>>() + size_of::<Option<WitnessTerminalOutcome>>() + size_of::<bool>(), depth: 1, ..Default::default() } } }
    /// ♻️ Invalidates outstanding ACK authority and retires the inline cursor on disconnect or completion.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> RetainedCloneStep {
        if self.closed { return RetainedCloneStep::Complete(Default::default()); }
        let copy = self.retirement_demands().copy_bytes;
        if !funded(grant, copy) { return RetainedCloneStep::Progress(Default::default()); }
        self.pending = None; self.receipt = None; self.closed = true;
        RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })
    }
    /// 🛑️ Abandons delivery while preserving a previously accepted successful terminal.
    pub fn abandon(&mut self, completed: bool, grant: RetainedCloneGrant) -> RetainedCloneStep {
        if self.closed { return RetainedCloneStep::Complete(Default::default()); }
        if !funded(grant, self.retirement_demands().copy_bytes) { return RetainedCloneStep::Progress(Default::default()); }
        if completed && self.decision.is_none() { self.decision = Some(WitnessTerminalOutcome::Complete); }
        self.close_step(grant)
    }
    /// 🏁️ Confirms that no page ACK authority remains.
    pub fn terminal_is_empty(&self) -> bool { self.closed && self.pending.is_none() }
}

#[cfg(test)]
#[path = "🧪️receipt/🦀️.rs"]
mod receipt_tests;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_exact_ack_advances_and_disconnect_closes_authority() {
        let f: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let pages: Vec<u16> = f["pages"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u16).collect();
        let mut cursor = WitnessDeliveryCursor::new(7, 42, 9, &pages).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let mut token = WitnessPageToken { receiver: 7, operation: 42, generation: 12, sequence: 0, attempt: 1 };
        for (index, row) in f["expected"].as_array().unwrap().iter().enumerate() {
            let next = cursor.next(&pages).unwrap().unwrap();
            if index < 2 { assert_eq!(next, WitnessNextPage::Fragment { index: index as u8, offset: row["offset"].as_u64().unwrap() as usize, length: row["length"].as_u64().unwrap() as u16 }); } else { assert_eq!(next, WitnessNextPage::Terminal); }
            if index == 2 { assert!(cursor.reserve(&pages, token, None, grant).is_err()); }
            assert!(matches!(cursor.reserve(&pages, token, if index == 2 { Some(WitnessTerminalOutcome::Complete) } else { None }, grant).unwrap(), RetainedCloneStep::Complete(_)));
            if index == 2 { assert_eq!(cursor.terminal_decision(), Some(WitnessTerminalOutcome::Complete)); }
            assert!(!cursor.acknowledge(WitnessPageToken { receiver: f["wrongReceiver"].as_u64().unwrap() as u32, ..token }));
            assert!(!cursor.acknowledge(WitnessPageToken { operation: token.operation + 1, ..token }));
            assert!(!cursor.acknowledge(WitnessPageToken { generation: token.generation + 1, ..token }));
            assert!(!cursor.acknowledge(WitnessPageToken { sequence: token.sequence + 1, ..token }));
            assert!(!cursor.acknowledge(WitnessPageToken { attempt: token.attempt + 1, ..token }));
            assert!(cursor.acknowledge(token)); assert!(!cursor.acknowledge(token));
            assert!(matches!(cursor.settle(&pages, grant).unwrap(), RetainedCloneStep::Complete(_)));
            token.sequence += 1;
        }
        assert_eq!(cursor.terminal_decision(), Some(WitnessTerminalOutcome::Complete));
        assert_eq!(cursor.birth_generation(), 9);
        assert!(cursor.next(&pages).unwrap().is_none());
        assert!(matches!(cursor.close_step(grant), RetainedCloneStep::Complete(_)));
        assert!(cursor.terminal_is_empty()); assert!(!cursor.acknowledge(token));
        let mut abandoned = WitnessDeliveryCursor::new(7, 42, 9, &pages).unwrap();
        assert!(matches!(abandoned.reserve(&pages, token, None, grant).unwrap(), RetainedCloneStep::Complete(_)));
        assert_eq!(abandoned.close_step(RetainedCloneGrant { maximum_items: 0, ..grant }).progress(), Default::default());
        assert!(!abandoned.terminal_is_empty());
        assert!(matches!(abandoned.close_step(grant), RetainedCloneStep::Complete(_)));
        assert!(!abandoned.acknowledge(token));
        let empty:[u16;0]=[];let mut deferred=WitnessDeliveryCursor::new(7,42,9,&empty).unwrap();
        assert!(matches!(deferred.abandon(true,grant),RetainedCloneStep::Complete(_)));
        assert_eq!(deferred.terminal_decision(),Some(WitnessTerminalOutcome::Complete));
        assert!(deferred.terminal_is_empty());
    }
}
