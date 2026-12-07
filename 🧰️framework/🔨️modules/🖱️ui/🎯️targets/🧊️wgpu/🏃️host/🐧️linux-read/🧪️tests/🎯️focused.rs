use super::*;
use super::super::adapter::{Message, Transport};
use super::super::{Action, RequestId};

#[derive(Debug)]
struct Peer { closed: bool }
impl Transport for Peer {
    fn submit(&mut self, _: Action, _: &mut Budget) -> Result<bool, ()> { Ok(true) }
    fn poll(&mut self, _: &mut [u8], _: &mut Budget) -> Result<Option<Message>, ()> { Ok(None) }
    fn close(&mut self) -> Result<bool, ()> { self.closed = true; Ok(true) }
}

#[test]
fn actual_window_revocation_poisoned_owned_transport_even_after_refocus() {
    let mut owner = X11FocusOwner::new(73).unwrap();
    owner.set_focused(true);
    let id = RequestId { operation: 1, generation: 1 };
    let atoms = Atoms { window: 10, selection: 20, target: 30, property: 40, incr: 50 };
    let mut adapter = FocusedAdapter::new(Peer { closed: false }, id, owner.reader(), atoms, 100, 8).unwrap();
    let mut budget = Budget { work: 1, copy_bytes: 4096 };
    assert_eq!(adapter.advance(id, 1, false, &mut [], &mut budget), Ok(Progress::Pending));
    owner.revoke(); owner.set_focused(true);
    let mut budget = Budget { work: 1, copy_bytes: 4096 };
    assert_eq!(adapter.advance(id, 1, false, &mut [], &mut budget), Err(AdapterFailure::StaleFocus));
    assert_eq!(adapter.close(id, &mut Budget { work: 1, copy_bytes: 0 }), Ok(true));
}

#[test]
fn unfocused_owner_cannot_create_transport_binding() {
    let owner = X11FocusOwner::new(73).unwrap();
    let id = RequestId { operation: 1, generation: 1 };
    let atoms = Atoms { window: 10, selection: 20, target: 30, property: 40, incr: 50 };
    assert!(FocusedAdapter::new(Peer { closed: false }, id, owner.reader(), atoms, 100, 8).is_err());
}

#[cfg(unix)]
#[test]
fn revocation_stops_actual_socket_before_first_request() {
    use std::io::{ErrorKind, Read};
    use std::os::unix::net::UnixStream;
    use super::super::wire::{ByteOrder, X11Transport};
    let (client, mut peer) = UnixStream::pair().unwrap();
    peer.set_nonblocking(true).unwrap();
    let atoms = Atoms { window: 10, selection: 20, target: 30, property: 40, incr: 50 };
    let transport = X11Transport::new(client, atoms, ByteOrder::Little, 0).unwrap();
    let mut owner = X11FocusOwner::new(73).unwrap(); owner.set_focused(true);
    let id = RequestId { operation: 1, generation: 1 };
    let mut adapter = FocusedAdapter::new_x11(transport, id, owner.reader(), atoms, 100, 8).ok().unwrap();
    owner.revoke();
    assert_eq!(adapter.advance(id, 1, false, &mut [], &mut Budget { work: 1, copy_bytes: 4096 }), Err(AdapterFailure::StaleFocus));
    assert_eq!(peer.read(&mut [0u8; 1]).unwrap_err().kind(), ErrorKind::WouldBlock);
    assert_eq!(adapter.close(id, &mut Budget { work: 1, copy_bytes: 0 }), Ok(true));
    assert_eq!(peer.read(&mut [0u8; 1]).unwrap(), 0);
}

#[cfg(unix)]
#[test]
fn cancellation_closes_a_partially_sent_request() {
    use std::io::{ErrorKind, Read};
    use std::os::unix::net::UnixStream;
    use super::super::wire::{ByteOrder, X11Transport};
    let (client, mut peer) = UnixStream::pair().unwrap(); peer.set_nonblocking(true).unwrap();
    let atoms = Atoms { window: 10, selection: 20, target: 30, property: 40, incr: 50 };
    let transport = X11Transport::new(client, atoms, ByteOrder::Little, 0).unwrap();
    let mut owner = X11FocusOwner::new(73).unwrap(); owner.set_focused(true);
    let id = RequestId { operation: 1, generation: 1 };
    let mut adapter = FocusedAdapter::new_x11(transport, id, owner.reader(), atoms, 100, 8).ok().unwrap();
    let mut grant = Budget { work: 1, copy_bytes: 3 };
    assert_eq!(adapter.advance(id, 1, false, &mut [], &mut grant), Ok(Progress::Pending));
    assert_eq!(grant.copy_bytes, 0);
    let mut bytes = [0u8; 8]; assert_eq!(peer.read(&mut bytes).unwrap(), 3);
    assert_eq!(adapter.advance(id, 1, true, &mut [], &mut Budget { work: 1, copy_bytes: 3 }), Err(AdapterFailure::Protocol(super::super::Failure::Cancelled)));
    assert_eq!(peer.read(&mut bytes).unwrap_err().kind(), ErrorKind::WouldBlock);
    assert_eq!(adapter.close(id, &mut Budget { work: 1, copy_bytes: 0 }), Ok(true));
    assert_eq!(peer.read(&mut bytes).unwrap(), 0);
}
