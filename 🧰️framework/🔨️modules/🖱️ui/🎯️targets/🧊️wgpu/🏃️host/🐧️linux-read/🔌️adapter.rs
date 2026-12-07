//! 🔌️ Fixed-buffer adapter between the ICCCM machine and a nonblocking X11 connection owner.
use super::{Action, Event, Failure, RequestId, X11Transfer};

/// 🪟️ Identifies the focused surface and its focus generation for one selection request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FocusLease { pub surface: u64, pub generation: u64 }
/// 🧷️ The requestor and exact atoms selected by the connection owner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Atoms { pub window: u32, pub selection: u32, pub target: u32, pub property: u32, pub incr: u32 }
/// ⛽️ Prepaid work and byte copies for one turn; a caller must reconcile these with its source loan.
/// Reconcile the consumed amount even when a turn fails; fixed control metadata needs separate funding.
pub struct Budget { pub work: u64, pub copy_bytes: usize }
/// 📡️ Replies and notifications normalized to one requestor connection.
pub enum Message {
    Selection { window: u32, selection: u32, target: u32, property: Option<u32> },
    PropertyNotify { window: u32, property: u32, new_value: bool },
    PropertyReply { window: u32, property: u32, kind: u32, format: u8, bytes_after: u32, length: usize },
    OwnerChanged,
}
/// 🚰️ The transport owns its connection/window and performs only nonblocking, bounded operations.
/// `poll` writes at most `destination.len()` bytes and normalizes 32-bit property values into native byte order.
/// The same logical destination and its contents must be retained across pending polls.
/// A successful `submit` means the request was sent in connection order, including property deletion.
pub trait Transport {
    fn submit(&mut self, action: Action, budget: &mut Budget) -> Result<bool, ()>;
    fn poll(&mut self, destination: &mut [u8], budget: &mut Budget) -> Result<Option<Message>, ()>;
    fn close(&mut self) -> Result<bool, ()>;
}
/// ⚠️ Transfer failures are distinct from transport and authority failures.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdapterFailure { Protocol(Failure), Transport, StaleFocus }
impl From<Failure> for AdapterFailure { fn from(value: Failure) -> Self { Self::Protocol(value) } }
/// 📬️ Data must remain private until `End`; failed transfers must discard it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Progress { Pending, Data(usize), Absent, End }

/// 📋️ Holds at most one property page and never retains a caller's output slice.
pub struct Adapter<T: Transport> {
    transport: T,
    transfer: X11Transfer,
    id: RequestId,
    focus: FocusLease,
    deadline: u64,
    atoms: Atoms,
    action: Option<Action>,
    pending_submit: bool,
    buffer: [u8; 4096],
    start: usize,
    end: usize,
    requested_bytes: usize,
    awaiting_delete_ack: bool,
    absent: bool,
    failed: bool,
    closed: bool,
}

impl<T: Transport> Adapter<T> {
    /// 🌱️ The supplied transport must own the named requestor and selected X11 connection.
    pub fn new(transport: T, id: RequestId, focus: FocusLease, atoms: Atoms, deadline: u64, limit: usize) -> Self {
        let (transfer, action) = X11Transfer::new(id, deadline, limit);
        Self { transport, transfer, id, focus, deadline, atoms, action: Some(action), pending_submit: false, buffer: [0; 4096], start: 0, end: 0, requested_bytes: 0, awaiting_delete_ack: false, absent: false, failed: false, closed: false }
    }
    /// ⏩️ Executes at most one platform operation or one bounded output copy per paid turn.
    pub fn advance(&mut self, id: RequestId, focus: Option<FocusLease>, now: u64, cancelled: bool, out: &mut [u8], budget: &mut Budget) -> Result<Progress, AdapterFailure> {
        if id != self.id { return Err(Failure::Stale.into()); }
        if self.closed { return Err(Failure::Closed.into()); }
        if self.failed { return Err(Failure::Protocol.into()); }
        let result = self.advance_inner(id, focus, now, cancelled, out, budget);
        if result.is_err() { self.failed = true; }
        result
    }
    fn advance_inner(&mut self, id: RequestId, focus: Option<FocusLease>, now: u64, cancelled: bool, out: &mut [u8], budget: &mut Budget) -> Result<Progress, AdapterFailure> {
        if budget.work == 0 { return Ok(Progress::Pending); }
        budget.work -= 1;
        if cancelled { return Err(Failure::Cancelled.into()); }
        if now >= self.deadline { return Err(Failure::Deadline.into()); }
        if focus != Some(self.focus) { return Err(AdapterFailure::StaleFocus); }
        if self.absent { return Ok(Progress::Absent); }
        if self.action == Some(Action::Complete) { return Ok(Progress::End); }
        self.transfer.advance(id, now, Event::Tick)?;
        if self.start < self.end {
            let count = (self.end - self.start).min(out.len()).min(budget.copy_bytes);
            if count == 0 { return Ok(Progress::Pending); }
            out[..count].copy_from_slice(&self.buffer[self.start..self.start + count]);
            self.start += count;
            budget.copy_bytes -= count;
            return Ok(Progress::Data(count));
        }
        if let Some(mut action) = self.action {
            if !self.pending_submit { if let Action::ReadProperty { offset_32, length_32 } = action {
                let units = (budget.copy_bytes / 4).max(1).min(length_32 as usize);
                action = Action::ReadProperty { offset_32, length_32: units as u32 };
                self.action = Some(action);
            } self.pending_submit = true; }
            if !self.transport.submit(action, budget).map_err(|_| AdapterFailure::Transport)? { return Ok(Progress::Pending); }
            self.action = None;
            self.pending_submit = false;
            if let Action::ReadProperty { length_32, .. } = action { self.requested_bytes = length_32 as usize * 4; }
            if action == Action::DeleteProperty && self.transfer.awaiting_final_deletion() {
                self.action = Some(self.transfer.advance(id, now, Event::PropertyDeleted)?.action);
            } else if action == Action::DeleteProperty && self.transfer.awaiting_property_notify() {
                self.awaiting_delete_ack = true;
            }
            return Ok(Progress::Pending);
        }
        let Some(message) = self.transport.poll(&mut self.buffer[..self.requested_bytes], budget).map_err(|_| AdapterFailure::Transport)? else { return Ok(Progress::Pending); };
        if let Message::PropertyReply { length, .. } = &message {
            if self.requested_bytes == 0 || *length > self.requested_bytes { return Err(Failure::Protocol.into()); }
        }
        let event = match message {
            Message::Selection { window, selection, target, property } if window == self.atoms.window && selection == self.atoms.selection && target == self.atoms.target && property.is_none_or(|value| value == self.atoms.property) => Event::SelectionNotify { available: property.is_some() },
            Message::PropertyNotify { window, property, new_value: false } if window == self.atoms.window && property == self.atoms.property && self.awaiting_delete_ack => { self.awaiting_delete_ack = false; return Ok(Progress::Pending); },
            Message::PropertyNotify { window, property, new_value: true } if window == self.atoms.window && property == self.atoms.property && !self.awaiting_delete_ack && self.transfer.awaiting_property_notify() => Event::PropertyNotify,
            Message::PropertyReply { window, property, kind, format, bytes_after, length } if window == self.atoms.window && property == self.atoms.property => {
                self.requested_bytes = 0;
                if kind == self.atoms.incr && format == 32 && length == 4 && bytes_after == 0 {
                    Event::Incremental { minimum_bytes: u32::from_ne_bytes(self.buffer[..4].try_into().unwrap()) }
                } else if kind == self.atoms.target && format == 8 {
                    Event::Text { bytes: &self.buffer[..length], bytes_after }
                } else { return Err(Failure::Protocol.into()); }
            },
            Message::OwnerChanged => Event::OwnerChanged,
            _ => return Ok(Progress::Pending),
        };
        match self.transfer.advance(id, now, event) {
            Ok(turn) => { self.start = 0; self.end = turn.bytes.len(); self.action = Some(turn.action); Ok(Progress::Pending) },
            Err(Failure::Unavailable) => { self.absent = true; Ok(Progress::Absent) },
            Err(error) => Err(error.into()),
        }
    }
    /// 🧹️ Retires the native owner under the original request identity; repeated close is harmless.
    pub fn close(&mut self, id: RequestId, budget: &mut Budget) -> Result<bool, AdapterFailure> {
        if id != self.id { return Err(Failure::Stale.into()); }
        if self.closed { return Ok(true); }
        if budget.work == 0 { return Ok(false); }
        budget.work -= 1;
        if !self.transport.close().map_err(|_| AdapterFailure::Transport)? { return Ok(false); }
        self.transfer.close(id)?;
        self.closed = true;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    const ID: RequestId = RequestId { operation: 11, generation: 3 };
    const FOCUS: FocusLease = FocusLease { surface: 7, generation: 4 };
    const ATOMS: Atoms = Atoms { window: 10, selection: 20, target: 30, property: 40, incr: 50 };
    #[derive(Default)]
    struct Peer { messages: VecDeque<(Message, Vec<u8>)>, actions: Vec<Action>, closes: usize }
    impl Transport for Peer {
        fn submit(&mut self, action: Action, _: &mut Budget) -> Result<bool, ()> { self.actions.push(action); Ok(true) }
        fn poll(&mut self, dst: &mut [u8], budget: &mut Budget) -> Result<Option<Message>, ()> {
            if self.messages.front().is_some_and(|(_, bytes)| bytes.len() > budget.copy_bytes) { return Ok(None); }
            let Some((message, bytes)) = self.messages.pop_front() else { return Ok(None); };
            budget.copy_bytes -= bytes.len();
            dst[..bytes.len()].copy_from_slice(&bytes);
            Ok(Some(message))
        }
        fn close(&mut self) -> Result<bool, ()> { self.closes += 1; Ok(true) }
    }
    fn selection() -> (Message, Vec<u8>) { (Message::Selection { window: 10, selection: 20, target: 30, property: Some(40) }, vec![]) }
    fn reply(kind: u32, format: u8, bytes: &[u8]) -> (Message, Vec<u8>) { (Message::PropertyReply { window: 10, property: 40, kind, format, bytes_after: 0, length: bytes.len() }, bytes.to_vec()) }
    fn budget() -> Budget { Budget { work: 1, copy_bytes: 4096 } }
    #[test]
    fn early_property_notification_does_not_preempt_selection_notify() {
        let mut peer = Peer::default();
        peer.messages.push_back((Message::PropertyNotify { window:10, property:40, new_value:true }, vec![]));
        peer.messages.push_back(selection()); peer.messages.push_back(reply(30, 8, b"ok"));
        let mut adapter = Adapter::new(peer, ID, FOCUS, ATOMS, 100, 8); let mut result = Vec::new();
        for _ in 0..32 { let mut out = [0; 8]; match adapter.advance(ID, Some(FOCUS), 1, false, &mut out, &mut budget()).unwrap() { Progress::Data(n) => result.extend_from_slice(&out[..n]), Progress::End => break, Progress::Pending => {}, Progress::Absent => panic!("expected text") } }
        assert_eq!(result, b"ok"); assert_eq!(adapter.close(ID, &mut budget()), Ok(true));
    }
    #[test]
    fn streams_funded_chunks_and_closes_once() {
        let mut peer = Peer::default();
        peer.messages.push_back(selection());
        peer.messages.push_back(reply(30, 8, b"hello"));
        let mut adapter = Adapter::new(peer, ID, FOCUS, ATOMS, 100, 5);
        let mut bytes = vec![];
        for _ in 0..20 {
            let mut out = [0; 2];
            match adapter.advance(ID, Some(FOCUS), 1, false, &mut out, &mut budget()).unwrap() {
                Progress::Data(n) => bytes.extend_from_slice(&out[..n]),
                Progress::End => break,
                Progress::Pending => {},
                Progress::Absent => panic!("expected text"),
            }
        }
        assert_eq!(bytes, b"hello");
        assert_eq!(adapter.advance(ID, Some(FOCUS), 1, false, &mut [], &mut budget()), Ok(Progress::End));
        assert_eq!(adapter.transport.actions, [Action::ConvertUtf8Selection, Action::ReadProperty { offset_32: 0, length_32: 1024 }, Action::DeleteProperty]);
        assert_eq!(adapter.close(ID, &mut budget()), Ok(true));
        assert_eq!(adapter.close(ID, &mut budget()), Ok(true));
        assert_eq!(adapter.transport.closes, 1);
    }
    #[test]
    fn stale_focus_and_malformed_property_poison_transfer() {
        let mut peer = Peer::default();
        peer.messages.push_back(selection());
        peer.messages.push_back(reply(30, 16, b"no"));
        let mut adapter = Adapter::new(peer, ID, FOCUS, ATOMS, 100, 10);
        for _ in 0..3 { assert_eq!(adapter.advance(ID, Some(FOCUS), 1, false, &mut [], &mut budget()), Ok(Progress::Pending)); }
        assert_eq!(adapter.advance(ID, Some(FOCUS), 1, false, &mut [], &mut budget()), Err(AdapterFailure::Protocol(Failure::Protocol)));
        assert_eq!(adapter.close(ID, &mut budget()), Ok(true));
        let mut adapter = Adapter::new(Peer::default(), ID, FOCUS, ATOMS, 100, 10);
        assert_eq!(adapter.advance(ID, None, 1, false, &mut [], &mut budget()), Err(AdapterFailure::StaleFocus));
        assert_eq!(adapter.advance(ID, Some(FOCUS), 1, false, &mut [], &mut budget()), Err(AdapterFailure::Protocol(Failure::Protocol)));
        assert_eq!(adapter.close(ID, &mut budget()), Ok(true));
    }
    #[test]
    fn incremental_peer_handshake_reaches_end() {
        let mut peer = Peer::default();
        peer.messages.push_back(selection());
        peer.messages.push_back(reply(50, 32, &3u32.to_ne_bytes()));
        peer.messages.push_back((Message::PropertyNotify { window: 10, property: 40, new_value: false }, vec![]));
        peer.messages.push_back((Message::PropertyNotify { window: 10, property: 40, new_value: true }, vec![]));
        peer.messages.push_back(reply(30, 8, b"abc"));
        peer.messages.push_back((Message::PropertyNotify { window: 10, property: 40, new_value: false }, vec![]));
        peer.messages.push_back((Message::PropertyNotify { window: 10, property: 40, new_value: true }, vec![]));
        peer.messages.push_back(reply(30, 8, b""));
        let mut adapter = Adapter::new(peer, ID, FOCUS, ATOMS, 100, 3);
        let mut bytes = vec![];
        let mut ended = false;
        for _ in 0..32 {
            let mut out = [0; 8];
            match adapter.advance(ID, Some(FOCUS), 1, false, &mut out, &mut budget()).unwrap() {
                Progress::Data(n) => bytes.extend_from_slice(&out[..n]),
                Progress::End => { ended = true; break; },
                Progress::Pending => {},
                Progress::Absent => panic!("expected text"),
            }
        }
        assert!(ended);
        assert_eq!(bytes, b"abc");
        assert_eq!(adapter.transport.actions.iter().filter(|action| **action == Action::DeleteProperty).count(), 3);
        assert_eq!(adapter.close(ID, &mut budget()), Ok(true));
    }
    #[test]
    fn constrained_byte_grant_limits_property_request() {
        let mut peer = Peer::default();
        peer.messages.push_back(selection());
        peer.messages.push_back((Message::PropertyReply { window: 10, property: 40, kind: 30, format: 8, bytes_after: 1, length: 4 }, b"abcd".to_vec()));
        peer.messages.push_back(reply(30, 8, b"e"));
        let mut adapter = Adapter::new(peer, ID, FOCUS, ATOMS, 100, 5);
        let mut bytes = vec![];
        for _ in 0..24 {
            let mut out = [0; 8];
            let mut grant = Budget { work: 1, copy_bytes: 4 };
            match adapter.advance(ID, Some(FOCUS), 1, false, &mut out, &mut grant).unwrap() {
                Progress::Data(n) => bytes.extend_from_slice(&out[..n]),
                Progress::End => break,
                Progress::Pending => {},
                Progress::Absent => panic!("expected text"),
            }
        }
        assert_eq!(bytes, b"abcde");
        assert!(adapter.transport.actions.contains(&Action::ReadProperty { offset_32: 0, length_32: 1 }));
        assert!(adapter.transport.actions.contains(&Action::ReadProperty { offset_32: 1, length_32: 1 }));
    }
    #[test]
    fn varying_grants_preserve_the_started_property_request() {
        #[derive(Default)]
        struct Partial { submitted: Option<Action>, selected: bool }
        impl Transport for Partial {
            fn submit(&mut self, action: Action, _: &mut Budget) -> Result<bool, ()> {
                if matches!(action, Action::ReadProperty { .. }) {
                    if let Some(first) = self.submitted { assert_eq!(action, first); Ok(true) }
                    else { self.submitted = Some(action); Ok(false) }
                } else { Ok(true) }
            }
            fn poll(&mut self, _: &mut [u8], _: &mut Budget) -> Result<Option<Message>, ()> {
                if self.selected { Ok(None) } else { self.selected = true; Ok(Some(selection().0)) }
            }
            fn close(&mut self) -> Result<bool, ()> { Ok(true) }
        }
        let mut adapter = Adapter::new(Partial::default(), ID, FOCUS, ATOMS, 100, 8);
        assert_eq!(adapter.advance(ID, Some(FOCUS), 1, false, &mut [], &mut budget()), Ok(Progress::Pending));
        assert_eq!(adapter.advance(ID, Some(FOCUS), 1, false, &mut [], &mut budget()), Ok(Progress::Pending));
        assert_eq!(adapter.advance(ID, Some(FOCUS), 1, false, &mut [], &mut Budget { work: 1, copy_bytes: 12 }), Ok(Progress::Pending));
        assert_eq!(adapter.advance(ID, Some(FOCUS), 1, false, &mut [], &mut Budget { work: 1, copy_bytes: 4 }), Ok(Progress::Pending));
        assert_eq!(adapter.transport.submitted, Some(Action::ReadProperty { offset_32: 0, length_32: 3 }));
        assert_eq!(adapter.close(ID, &mut budget()), Ok(true));
    }

}
