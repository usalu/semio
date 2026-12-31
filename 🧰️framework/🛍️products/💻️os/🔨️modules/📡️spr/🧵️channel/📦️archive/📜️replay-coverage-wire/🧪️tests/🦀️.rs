//! 🧪️ Replay coverage wire protocol examples and bounds.
use super::*;

#[test]
fn decodes_command_examples() {
    let scope = Scope { operation: 9, generation: 2 };
    let cases: &[(&[u8], Action<'_>)] = &[
        (&[0, 3, b'd', b'o', b'c', 7, 1, 3], Action::Begin { document: "doc", inspection: 7, frames: 1, bytes: 3 }),
        (&[1, 9, 2, 0, 1, 3, 2, 10, 11], Action::Append { scope, ordinal: 0, offset: 1, frame_bytes: 3, chunk: &[10, 11] }),
        (&[2, 9, 2], Action::Seal(scope)),
        (&[3, 9, 2], Action::Poll(scope)),
        (&[4, 9, 2, 1, 2], Action::Read { scope, offset: 1, maximum_items: 2 }),
        (&[5, 9, 2], Action::Cancel(scope)),
        (&[6, 9, 2], Action::Acknowledge(scope)),
    ];
    for &(body, action) in cases {
        assert_eq!(decode_command_body(42, body), Some(Command { sequence: 42, action }));
        let mut envelope = vec![42];
        envelope.extend_from_slice(body);
        assert_eq!(decode_command(&envelope), Some(Command { sequence: 42, action }));
    }
}

#[test]
fn rejects_invalid_commands() {
    for body in [
        &[0, 0, 7, 1, 3][..],
        &[0, 1, 255, 7, 1, 3],
        &[0, 1, b'd', 7, 0, 3],
        &[0, 1, b'd', 7, 2, 1],
        &[1, 9, 2, 0, 2, 3, 2, 10, 11],
        &[4, 9, 2, 0, 0],
        &[2, 0x89, 0, 2],
        &[2, 9, 2, 0],
        &[7],
    ] {
        assert_eq!(decode_command_body(42, body), None);
    }
    assert_eq!(decode_command_body(42, &vec![0; MAXIMUM_BODY_BYTES + 1]), None);
}

#[test]
fn encodes_reply_examples_and_rejects_invalid_bounds() {
    let scope = Scope { operation: 9, generation: 2 };
    let cases: &[(ReplyKind<'_>, &[u8])] = &[
        (ReplyKind::Begun, &[0, 9, 2]),
        (ReplyKind::Appended(2), &[1, 9, 2, 2]),
        (ReplyKind::Sealed, &[2, 9, 2]),
        (ReplyKind::Status { state: State::Running, completed: 1, total: 3 }, &[3, 9, 2, 1, 1, 3]),
        (ReplyKind::Page { offset: 0, indices: &[1, 3], done: true }, &[4, 9, 2, 0, 2, 1, 3, 1]),
        (ReplyKind::Cancelled, &[5, 9, 2]),
        (ReplyKind::Acknowledged, &[6, 9, 2]),
    ];
    for &(kind, body) in cases {
        let reply = Reply { sequence: 9, scope, kind };
        assert_eq!(encode_reply_body(reply).as_deref(), Some(body));
        let mut envelope = vec![9];
        envelope.extend_from_slice(body);
        assert_eq!(encode_reply(reply), Some(envelope));
    }
    for kind in [
        ReplyKind::Appended(CHUNK_BYTES + 1),
        ReplyKind::Status { state: State::Ready, completed: 2, total: 1 },
        ReplyKind::Page { offset: 0, indices: &[], done: false },
        ReplyKind::Page { offset: 0, indices: &[2, 2], done: true },
        ReplyKind::Page { offset: FRAMES, indices: &[0], done: true },
    ] {
        assert_eq!(encode_reply_body(Reply { sequence: 9, scope, kind }), None);
    }
    assert_eq!(encode_reply_body(Reply { sequence: 8, scope, kind: ReplyKind::Begun }), None);
}
