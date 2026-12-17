//! 📦 SVG command source ownership handoff candidate.
#[derive(Debug, PartialEq, Eq)]
pub enum Receive { Pending, Ready, Cancelled, Repeated }
#[derive(Default)]
pub struct SourceTransfer { source: Option<String>, received: bool, cancelled: bool }
impl SourceTransfer {
    /// 📥 Transfers the original String allocation only when the caller funds the state change.
    pub fn receive(&mut self, source: &mut String, granted: bool, cancelled: bool) -> Receive {
        if cancelled { self.cancelled = true; }
        if self.cancelled { return Receive::Cancelled; }
        if self.received { return Receive::Repeated; }
        if !granted { return Receive::Pending; }
        self.source = Some(std::mem::take(source));
        self.received = true;
        Receive::Ready
    }
    /// 📤 Transfers the allocation onward to the parser once.
    pub fn take(&mut self, cancelled: bool) -> Option<String> {
        if cancelled { self.cancelled = true; }
        if self.cancelled { return None; }
        self.source.take()
    }
    /// 🧺 Hands the retained allocation to a retirement owner.
    pub fn take_for_retirement(&mut self) -> Option<String> { self.source.take() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn move_preserves_allocation_and_old_owner_drop() {
        let expected = "<svg>é🌍</svg>";
        let mut old = String::with_capacity(4096);
        old.push_str(expected);
        let ptr = old.as_ptr(); let cap = old.capacity();
        let mut transfer = SourceTransfer::default();
        assert_eq!(transfer.receive(&mut old, false, false), Receive::Pending);
        assert_eq!(old, expected);
        assert_eq!(transfer.receive(&mut old, true, false), Receive::Ready);
        assert!(old.is_empty()); drop(old);
        let source = transfer.take(false).unwrap();
        assert_eq!(source, expected); assert_eq!(source.as_ptr(), ptr); assert_eq!(source.capacity(), cap);
        assert!(transfer.take(false).is_none());
    }
    #[test]
    fn cancellation_and_retirement_keep_exact_owner() {
        let mut old = String::from("<svg>é🌍</svg>");
        let ptr = old.as_ptr(); let mut transfer = SourceTransfer::default();
        assert_eq!(transfer.receive(&mut old, true, true), Receive::Cancelled);
        assert_eq!(old.as_ptr(), ptr);
        assert_eq!(transfer.receive(&mut old, true, false), Receive::Cancelled);
        transfer = SourceTransfer::default();
        assert_eq!(transfer.receive(&mut old, true, false), Receive::Ready);
        assert_eq!(transfer.receive(&mut old, true, false), Receive::Repeated);
        assert!(transfer.take(true).is_none());
        assert!(transfer.take(false).is_none());
        let retired = transfer.take_for_retirement().unwrap();
        assert_eq!(retired.as_ptr(), ptr); assert_eq!(retired, "<svg>é🌍</svg>");
        assert!(transfer.take_for_retirement().is_none());
    }
    #[test]
    fn empty_payload_is_still_a_received_value() {
        let mut old=String::new(); let mut transfer=SourceTransfer::default();
        assert_eq!(transfer.receive(&mut old,true,false),Receive::Ready);
        assert_eq!(transfer.take(false),Some(String::new()));
    }
}
