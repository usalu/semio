use super::*;
use serde_json::Value;

fn hex(text: &str) -> Vec<u8> {
    text.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect()
}

fn word(fields: &Value, key: &str) -> u64 { fields[key].as_str().unwrap().parse().unwrap() }
fn small(fields: &Value, key: &str) -> u32 { fields[key].as_u64().unwrap().try_into().unwrap() }
fn scope(fields: &Value) -> Scope {
    Scope { operation: word(fields, "operation"), generation: word(fields, "generation") }
}

#[test]
fn neutral_replay_vectors_match_the_native_codec() {
    let source = include_str!("../../../../../../../../🔨️modules/🧾️app-channel/📜️replay-coverage-wire/🗃️vectors.json");
    let vectors: Vec<Value> = serde_json::from_str(source).unwrap();
    for row in vectors {
        let bytes = hex(row["hex"].as_str().unwrap());
        let fields = &row["fields"];
        let sequence = word(fields, "seq");
        let name = row["name"].as_str().unwrap();
        let mut at = 0;
        assert_eq!(read_varint_u64(bytes.as_slice(), &mut at).unwrap(), sequence);
        if row["direction"] == "command" {
            let chunk = fields["chunk"].as_str().map(hex).unwrap_or_default();
            let action = match name {
                "begin" => Action::Begin { document: fields["document"].as_str().unwrap(), inspection: word(fields, "inspection"), frames: small(fields, "frameCount"), bytes: word(fields, "totalBytes") },
                "append" => Action::Append { scope: scope(fields), ordinal: small(fields, "ordinal"), offset: small(fields, "offset"), frame_bytes: small(fields, "frameBytes"), chunk: &chunk },
                "seal" => Action::Seal(scope(fields)),
                "poll" => Action::Poll(scope(fields)),
                "read" => Action::Read { scope: scope(fields), offset: small(fields, "offset"), maximum_items: small(fields, "maximumItems") },
                "cancel" => Action::Cancel(scope(fields)),
                "acknowledge" => Action::Acknowledge(scope(fields)),
                _ => panic!("unknown command vector"),
            };
            assert_eq!(decode_command(&bytes), Some(Command { sequence, action }));
            assert_eq!(decode_command_body(sequence, &bytes[at..]), Some(Command { sequence, action }));
            for end in 0..bytes.len() { assert!(decode_command(&bytes[..end]).is_none()); }
            let mut trailing = bytes;
            trailing.push(0);
            assert!(decode_command(&trailing).is_none());
        } else {
            let indices = fields["indices"].as_array().into_iter().flatten().map(|value| value.as_u64().unwrap() as u32).collect::<Vec<_>>();
            let kind = match name {
                "begin" => ReplyKind::Begun,
                "append" => ReplyKind::Appended(small(fields, "acceptedBytes")),
                "seal" => ReplyKind::Sealed,
                "poll" => {
                    let state = match fields["state"].as_str().unwrap() {
                        "pending" => State::Pending,
                        "running" => State::Running,
                        "ready" => State::Ready,
                        "cancelled" => State::Cancelled,
                        "fault" => State::Fault,
                        _ => panic!("unknown state vector"),
                    };
                    ReplyKind::Status { state, completed: word(fields, "completed"), total: word(fields, "total") }
                }
                "read" => ReplyKind::Page { offset: small(fields, "offset"), indices: &indices, done: fields["done"].as_bool().unwrap() },
                "cancel" => ReplyKind::Cancelled,
                "acknowledge" => ReplyKind::Acknowledged,
                _ => panic!("unknown reply vector"),
            };
            let reply = Reply { sequence, scope: scope(fields), kind };
            assert_eq!(encode_reply_body(reply).as_deref(), Some(&bytes[at..]));
            assert_eq!(encode_reply(reply), Some(bytes));
        }
    }
}

#[test]
fn rejects_noncanonical_requests_and_invalid_replies() {
    assert!(decode_command(&hex("8000000164000101")).is_none());
    assert!(decode_command(&hex("000001ff000101")).is_none());
    assert!(decode_command(&hex("0101020300030301aa")).is_none());
    assert!(decode_command_body(0, &vec![0; MAXIMUM_BODY_BYTES + 1]).is_none());
    let scope = Scope { operation: 2, generation: 1 };
    for kind in [
        ReplyKind::Begun,
        ReplyKind::Appended(CHUNK_BYTES + 1),
        ReplyKind::Status { state: State::Ready, completed: 2, total: 1 },
        ReplyKind::Page { offset: 0, indices: &[1, 1], done: true },
        ReplyKind::Page { offset: 0, indices: &[], done: false },
    ] {
        assert!(encode_reply(Reply { sequence: 0, scope, kind }).is_none());
    }
}
