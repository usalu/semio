use super::*;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

fn grant() -> super::super::adapter::Budget { super::super::adapter::Budget { work: 1, copy_bytes: 8192 } }
fn atoms() -> Atoms { Atoms { window: 10, selection: 20, target: 30, property: 40, incr: 50 } }
fn little_u32(value: u32) -> [u8; 4] { value.to_le_bytes() }
fn read_peer(peer: &mut UnixStream, n: usize) -> Vec<u8> { let mut out = vec![0; n]; peer.read_exact(&mut out).unwrap(); out }
fn hex(value: &[u8]) -> String { value.iter().map(|b| format!("{b:02x}")).collect() }
fn fixture_value<'a>(fixture: &'a str, key: &str) -> &'a str { fixture.split_once(&format!("\"{key}\": \"" )).unwrap().1.split_once('"').unwrap().0 }

#[test]
fn real_nonblocking_socket_carries_selection_and_bounded_property() {
    let (client, mut peer) = UnixStream::pair().unwrap();
    let mut transport = X11Transport::new(client, atoms(), ByteOrder::Little, 0).unwrap();
    let fixture = include_str!("🧮️x11-wire.json");
    assert!(transport.submit(Action::ConvertUtf8Selection, &mut grant()).unwrap());
    assert_eq!(hex(&read_peer(&mut peer, 24)), fixture_value(fixture, "convert"));
    let mut event = [0u8; 32]; event[0] = 31;
    event[8..12].copy_from_slice(&little_u32(10)); event[12..16].copy_from_slice(&little_u32(20)); event[16..20].copy_from_slice(&little_u32(30)); event[20..24].copy_from_slice(&little_u32(40));
    peer.write_all(&event[..9]).unwrap(); assert!(transport.poll(&mut [], &mut grant()).unwrap().is_none());
    peer.write_all(&event[9..]).unwrap();
    assert!(matches!(transport.poll(&mut [], &mut grant()).unwrap(), Some(Message::Selection { window:10, selection:20, target:30, property:Some(40) })));
    assert!(transport.submit(Action::ReadProperty { offset_32:3, length_32:7 }, &mut grant()).unwrap());
    assert_eq!(hex(&read_peer(&mut peer, 24)), fixture_value(fixture, "read"));
    let mut reply = [0u8; 40]; reply[0] = 1; reply[1] = 8; reply[2..4].copy_from_slice(&2u16.to_le_bytes()); reply[4..8].copy_from_slice(&2u32.to_le_bytes()); reply[8..12].copy_from_slice(&30u32.to_le_bytes()); reply[16..20].copy_from_slice(&5u32.to_le_bytes()); reply[32..37].copy_from_slice(b"hello");
    peer.write_all(&reply[..32]).unwrap(); let mut output = [0u8; 28]; assert!(transport.poll(&mut output, &mut grant()).unwrap().is_none());
    peer.write_all(&reply[32..]).unwrap();
    assert!(matches!(transport.poll(&mut output, &mut grant()).unwrap(), Some(Message::PropertyReply { length:5, bytes_after:0, .. })));
    assert_eq!(&output[..5], b"hello");
    assert!(transport.submit(Action::DeleteProperty, &mut grant()).unwrap()); assert_eq!(hex(&read_peer(&mut peer, 12)), fixture_value(fixture, "delete"));
    assert!(transport.close().unwrap()); assert!(transport.close().unwrap()); let mut b=[0u8;1]; assert_eq!(peer.read(&mut b).unwrap(),0);
}

#[test]
fn big_endian_incr_value_is_normalized_to_native_order() {
    let (client, mut peer) = UnixStream::pair().unwrap(); let mut transport = X11Transport::new(client, atoms(), ByteOrder::Big, 0).unwrap();
    assert!(transport.poll(&mut [], &mut grant()).unwrap().is_none());
    assert!(transport.submit(Action::ReadProperty { offset_32:0, length_32:1 }, &mut grant()).unwrap());
    let request = read_peer(&mut peer, 24); assert_eq!(&request[2..4], &6u16.to_be_bytes());
    let mut reply = [0u8;36]; reply[0]=1; reply[1]=32; reply[2..4].copy_from_slice(&1u16.to_be_bytes()); reply[4..8].copy_from_slice(&1u32.to_be_bytes()); reply[8..12].copy_from_slice(&50u32.to_be_bytes()); reply[16..20].copy_from_slice(&1u32.to_be_bytes()); reply[32..36].copy_from_slice(&0x01020304u32.to_be_bytes());
    peer.write_all(&reply).unwrap(); let mut output=[0u8;4]; assert!(transport.poll(&mut output, &mut grant()).unwrap().is_none());
    assert!(matches!(transport.poll(&mut output, &mut grant()).unwrap(), Some(Message::PropertyReply { kind:50, format:32, length:4, .. })));
    assert_eq!(u32::from_ne_bytes(output), 0x01020304); assert!(transport.close().unwrap());
}

#[test]
fn wrong_reply_sequence_and_excess_wire_length_fail_closed() {
    for case in 0..3 {
        let excessive = case == 1; let synthetic_reply = case == 2;
        let (client, mut peer) = UnixStream::pair().unwrap(); let mut transport = X11Transport::new(client, atoms(), ByteOrder::Little, 0).unwrap();
        assert!(transport.submit(Action::ReadProperty { offset_32:0, length_32:1 }, &mut grant()).unwrap()); let _ = read_peer(&mut peer, 24);
        let mut reply = [0u8; 32]; reply[0]=if synthetic_reply { 0x81 } else { 1 }; reply[1]=8; reply[2..4].copy_from_slice(&(if excessive || synthetic_reply {1u16} else {2u16}).to_le_bytes()); if excessive { reply[4..8].copy_from_slice(&1025u32.to_le_bytes()); }
        peer.write_all(&reply).unwrap(); assert!(transport.poll(&mut [0u8;4], &mut grant()).is_err()); assert!(transport.close().unwrap());
    }
}

#[test]
fn real_socket_peer_drives_incremental_transfer_without_stale_property_events() {
    use super::super::adapter::{Adapter, Budget, FocusLease, Progress};
    use super::super::RequestId;
    use std::{thread, time::Duration};
    let (client, mut peer) = UnixStream::pair().unwrap(); peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let server = thread::spawn(move || {
        let event = |kind: u8, window: u32, atom: u32, state: u8| { let mut e = [0u8;32]; e[0] = kind; e[4..8].copy_from_slice(&window.to_le_bytes()); e[8..12].copy_from_slice(&atom.to_le_bytes()); e[16] = state; e };
        let response = |sequence: u16, kind: u32, format: u8, value: &[u8]| { let words = value.len().div_ceil(4); let mut r = vec![0u8;32 + words * 4]; r[0] = 1; r[1] = format; r[2..4].copy_from_slice(&sequence.to_le_bytes()); r[4..8].copy_from_slice(&(words as u32).to_le_bytes()); r[8..12].copy_from_slice(&kind.to_le_bytes()); let count = if format == 32 { value.len() / 4 } else { value.len() }; r[16..20].copy_from_slice(&(count as u32).to_le_bytes()); r[32..32 + value.len()].copy_from_slice(value); r };
        assert_eq!(read_peer(&mut peer, 24)[0], 24);
        let mut selected = [0u8;32]; selected[0]=31; selected[8..12].copy_from_slice(&10u32.to_le_bytes()); selected[12..16].copy_from_slice(&20u32.to_le_bytes()); selected[16..20].copy_from_slice(&30u32.to_le_bytes()); selected[20..24].copy_from_slice(&40u32.to_le_bytes()); peer.write_all(&selected).unwrap();
        assert_eq!(read_peer(&mut peer, 24)[0], 20); peer.write_all(&response(2, 50, 32, &3u32.to_le_bytes())).unwrap();
        assert_eq!(read_peer(&mut peer, 12)[0], 19); peer.write_all(&event(28, 10, 40, 0)).unwrap(); peer.write_all(&event(28, 10, 40, 1)).unwrap(); peer.write_all(&event(28, 10, 40, 0)).unwrap();
        assert_eq!(read_peer(&mut peer, 24)[0], 20); peer.write_all(&response(4, 30, 8, b"abc")).unwrap();
        assert_eq!(read_peer(&mut peer, 12)[0], 19); peer.write_all(&event(28, 10, 40, 1)).unwrap(); peer.write_all(&event(28, 10, 40, 0)).unwrap();
        assert_eq!(read_peer(&mut peer, 24)[0], 20); peer.write_all(&response(6, 30, 8, b"")).unwrap(); assert_eq!(read_peer(&mut peer, 12)[0], 19);
    });
    let transport = X11Transport::new(client, atoms(), ByteOrder::Little, 0).unwrap();
    let id = RequestId { operation:1, generation:1 }; let focus = FocusLease { surface:7, generation:4 };
    let mut adapter = Adapter::new(transport, id, focus, atoms(), 100, 8); let mut actual = Vec::new(); let mut completed = false;
    for _ in 0..100_000 { let mut output = [0u8;8]; let mut budget = Budget { work:1, copy_bytes:4096 }; match adapter.advance(id, Some(focus), 1, false, &mut output, &mut budget).unwrap() { Progress::Data(n) => actual.extend_from_slice(&output[..n]), Progress::End => { completed = true; break; }, Progress::Pending => {}, Progress::Absent => panic!("expected text") } thread::yield_now(); }
    assert!(completed); assert_eq!(actual, b"abc"); assert!(adapter.close(id, &mut Budget { work:1, copy_bytes:0 }).unwrap()); server.join().unwrap();
}

#[test]
fn tiny_grants_charge_partial_wire_io_and_payload_copies() {
    use super::super::adapter::Budget;
    let fixture = include_str!("⛽️funding.json");
    let number = |key: &str| -> usize { fixture.split_once(&format!("\"{key}\": ")).unwrap().1.split(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap() };
    let quantum = number("grant"); let requests = number("requestBytes") / quantum;
    let (client, mut peer) = UnixStream::pair().unwrap();
    let mut transport = X11Transport::new(client, atoms(), ByteOrder::Little, 0).unwrap();
    let action = Action::ReadProperty { offset_32: 0, length_32: 2 };
    for i in 0..requests {
        let mut grant = Budget { work: 1, copy_bytes: quantum };
        assert_eq!(transport.submit(action, &mut grant).unwrap(), i + 1 == requests);
        assert_eq!(grant.copy_bytes, 0);
    }
    assert_eq!(read_peer(&mut peer, 24)[0], 20);
    let mut reply = [0u8; 40]; reply[0]=1; reply[1]=8; reply[2..4].copy_from_slice(&1u16.to_le_bytes());
    reply[4..8].copy_from_slice(&2u32.to_le_bytes()); reply[8..12].copy_from_slice(&30u32.to_le_bytes());
    reply[16..20].copy_from_slice(&5u32.to_le_bytes()); reply[32..37].copy_from_slice(b"hello");
    peer.write_all(&reply).unwrap();
    let mut output = [0u8; 8]; let mut charged = 0;
    for _ in 0..64 {
        let mut grant = Budget { work: 1, copy_bytes: quantum };
        let message = transport.poll(&mut output, &mut grant).unwrap();
        charged += quantum - grant.copy_bytes;
        if matches!(message, Some(Message::PropertyReply { length: 5, .. })) { break; }
    }
    assert_eq!(charged, number("receivedCharge"));
    assert_eq!(&output[..5], b"hello");
    assert!(transport.close().unwrap());
}

#[test]
fn invalid_connection_admission_returns_the_original_socket() {
    use std::io::ErrorKind;
    let (client, mut peer) = UnixStream::pair().unwrap(); peer.set_nonblocking(true).unwrap();
    let mut invalid = atoms(); invalid.window = 0;
    let (original, ()) = match X11Transport::new(client, invalid, ByteOrder::Little, 0) { Err(error) => error, Ok(_) => panic!("invalid X11 requestor must be refused") };
    assert_eq!(peer.read(&mut [0u8; 1]).unwrap_err().kind(), ErrorKind::WouldBlock);
    drop(original);
    assert_eq!(peer.read(&mut [0u8; 1]).unwrap(), 0);
}

#[test]
fn sole_connection_close_waits_for_original_work() {
    use std::io::ErrorKind;
    use super::super::adapter::{Adapter, Budget, FocusLease};
    use super::super::RequestId;
    let fixture = include_str!("🔒️custody.json");
    assert!(fixture.contains("\"closedBefore\": false") && fixture.contains("\"closedAfter\": true"));
    let (client, mut peer) = UnixStream::pair().unwrap(); peer.set_nonblocking(true).unwrap();
    let transport = X11Transport::new(client, atoms(), ByteOrder::Little, 0).unwrap();
    let id = RequestId { operation: 1, generation: 1 };
    let mut adapter = Adapter::new(transport, id, FocusLease { surface: 7, generation: 4 }, atoms(), 100, 8);
    assert_eq!(adapter.close(id, &mut Budget { work: 0, copy_bytes: 0 }), Ok(false));
    assert_eq!(peer.read(&mut [0u8; 1]).unwrap_err().kind(), ErrorKind::WouldBlock);
    assert_eq!(adapter.close(id, &mut Budget { work: 1, copy_bytes: 0 }), Ok(true));
    assert_eq!(peer.read(&mut [0u8; 1]).unwrap(), 0);
}
