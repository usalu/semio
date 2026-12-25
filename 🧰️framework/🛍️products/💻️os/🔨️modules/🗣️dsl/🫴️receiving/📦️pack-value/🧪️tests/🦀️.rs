//! 🧫️ Authored tagged pack wire values share the normative operation codec.

use super::*;
use protocol::OpBinary;
#[path="../../🧪️tests/🧰️bank.rs"]
mod bank;

const ORIGINAL_PROTOCOL: &str = include_str!("../../🧪️tests/🧫️fixtures/🏷️protocol.semio");

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive)]
enum TaggedPackValueMutation {
    Remove { text: String },
    Rename { text: String },
    SetTitle { text: String },
}

impl OpBinary for TaggedPackValueMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        tagged_value_binary::encode_op(ORIGINAL_PROTOCOL, tagged_value_binary::VariantTag::Key, self)
    }

    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        tagged_value_binary::decode_op(ORIGINAL_PROTOCOL, tagged_value_binary::VariantTag::Key, bytes)
    }
}

crate::original_pack_value_operation_receiving!(TaggedPackValueMutation, tagged_key = ORIGINAL_PROTOCOL);

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive)]
#[value(tag = "mutation", rename_all = "camelCase")]
enum FieldTaggedPackValueMutation {
    Remove { text: String },
    Rename {
        text: String,
        #[value(default, skip_serializing_if = "Option::is_none")]
        position: Option<[f64; 3]>,
        #[value(default, skip_serializing_if = "Option::is_none")]
        orientation: Option<[f64; 4]>,
    },
    SetTitle { text: String },
}

impl OpBinary for FieldTaggedPackValueMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        tagged_value_binary::encode_op(ORIGINAL_PROTOCOL, tagged_value_binary::VariantTag::Field("mutation"), self)
    }

    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        tagged_value_binary::decode_op(ORIGINAL_PROTOCOL, tagged_value_binary::VariantTag::Field("mutation"), bytes)
    }
}

crate::original_pack_value_operation_receiving!(FieldTaggedPackValueMutation, tagged_field = (ORIGINAL_PROTOCOL, "mutation"));

#[test]
fn original_tagged_pack_value_receives_field_payload_and_refuses_a_second_discriminator() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🏷️tagged.json")).unwrap();
    let expected = FieldTaggedPackValueMutation::Rename { text: fixture["text"].as_str().unwrap().into(), position:None, orientation:None };
    let bytes: Vec<u8> = serde_json::from_value(fixture["packWire"].clone()).unwrap();
    assert_eq!(expected.encode_op().unwrap(), bytes);
    let quantum = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 65536, maximum_release_bytes: 131072, maximum_depth: 64 };
    let stock = ReceivingStock { stock: RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, ..quantum }, quantum, fuel: 1 << 20 };
    assert_eq!(receive_to_completion::<FieldTaggedPackValueMutation>(&bytes,(0,bytes.len()),stock).unwrap(),expected);
    let coordinates=FieldTaggedPackValueMutation::Rename { text:String::from("view"),position:Some([1.5,-2.0,3.0]),orientation:Some([0.0,0.0,0.0,1.0]) };
    let wire=coordinates.encode_op().unwrap();
    assert_eq!(FieldTaggedPackValueMutation::decode_op(&wire).unwrap(),coordinates);
    assert_eq!(receive_to_completion::<FieldTaggedPackValueMutation>(&wire,(0,wire.len()),stock).unwrap(),coordinates);
    let field_tag_prefix: Vec<u8> = serde_json::from_value(fixture["malformed"]["fieldTagPrefix"].clone()).unwrap();
    assert!(bytes.starts_with(&field_tag_prefix));
    for payload in [DslValue::Null,DslValue::Object(vec![("mutation".into(),DslValue::String("rename".into()))])] {
        let mut malformed = field_tag_prefix.clone();
        malformed.extend(semio_os_pack::pack_rt::encode_wire_value(&payload));
        assert!(FieldTaggedPackValueMutation::decode_op(&malformed).is_err());
        let error=receive_to_completion::<FieldTaggedPackValueMutation>(&malformed,(0,malformed.len()),stock).unwrap_err();
        assert_eq!(error.refusal_kind(),Some(ValueRefusalKind::InvalidValue),"{error:?}");
    }
}

#[test]
fn original_tagged_pack_value_receives_the_protocol_variant_and_exact_payload_range() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🏷️tagged.json")).unwrap();
    let expected = TaggedPackValueMutation::Rename { text: fixture["text"].as_str().unwrap().into() };
    let encoded: Vec<u8> = serde_json::from_value(fixture["packWire"].clone()).unwrap();
    assert_eq!(expected.encode_op().unwrap(), encoded);
    let mut source = vec![0xff, 0xff];
    let start = source.len();
    source.extend_from_slice(&encoded);
    let end = source.len();
    source.push(fixture["malformed"]["trailingByte"].as_u64().unwrap() as u8);
    let grant = RetainedCloneGrant {
        maximum_items: 64,
        maximum_copy_bytes: 1 << 19,
        maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 2 << 20,
        maximum_depth: 128,
    };
    let stock = ReceivingStock {
        stock: RetainedCloneGrant {
            maximum_items: 1 << 20,
            maximum_copy_bytes: 1 << 24,
            maximum_capacity_bytes: 1 << 24,
            maximum_release_bytes: 1 << 24,
            maximum_depth: grant.maximum_depth,
        },
        quantum: grant,
        fuel: 1 << 20,
    };
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
    let refused = TaggedPackValueMutation::admit_receiving(&source, (start, end), denied);
    assert_eq!(refused.work, 0);
    assert!(refused.result.unwrap().is_none());
    let output = receive_to_completion::<TaggedPackValueMutation>(&source, (start, end), stock).unwrap();
    assert_eq!(output, expected);
    assert_eq!(output, TaggedPackValueMutation::decode_op(&encoded).unwrap());
    let malformed = ReceivingStock { fuel: fixture["malformed"]["fuel"].as_u64().unwrap(), ..stock };
    for end in [start + 2, end + 1] {
        let error = receive_to_completion::<TaggedPackValueMutation>(&source, (start, end), malformed).unwrap_err();
        assert_eq!(error.refusal_kind(), Some(ValueRefusalKind::InvalidValue), "{error:?}");
    }

    let remove = TaggedPackValueMutation::Remove { text: fixture["text"].as_str().unwrap().into() };
    let wire = remove.encode_op().unwrap();
    assert_eq!(wire[1] as u64, fixture["firstTag"].as_u64().unwrap());
    assert_eq!(receive_to_completion::<TaggedPackValueMutation>(&wire, (0, wire.len()), stock).unwrap(), remove);
}

#[test]
fn original_tagged_pack_value_resumes_a_large_body_after_copy_denial() {
    use bank::OperationBank;
    use semio_framework_value_native_owned::OriginalSourceTurnIssuer;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🏷️tagged.json")).unwrap();
    let profile = &fixture["large"];
    let body = profile["bodyBytes"].as_u64().unwrap() as usize;
    let text = fixture["text"].as_str().unwrap().repeat(profile["repetitions"].as_u64().unwrap() as usize);
    assert!(text.len() > body && body >= 2);
    let expected = TaggedPackValueMutation::Rename { text };
    let wire = expected.encode_op().unwrap();
    assert_eq!(wire.len(), profile["wireBytes"].as_u64().unwrap() as usize);
    let inline_prefix: Vec<u8> = serde_json::from_value(profile["inlinePrefix"].clone()).unwrap();
    assert!(wire.starts_with(&inline_prefix));
    let quantum = RetainedCloneGrant {
        maximum_items: 64,
        maximum_copy_bytes: 1 << 19,
        maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 2 << 20,
        maximum_depth: 128,
    };
    let stock = RetainedCloneGrant {
        maximum_items: 1 << 20,
        maximum_copy_bytes: 1 << 24,
        maximum_capacity_bytes: 1 << 24,
        maximum_release_bytes: 1 << 24,
        ..quantum
    };
    let issuer = OriginalSourceTurnIssuer::new();
    let dispatch = issuer.issue().unwrap();
    let mut bank = OperationBank::new(quantum, stock, 1 << 20, dispatch.identity());
    let mut checkpoint = |_| true;
    let mut native = NativeDecodeControl::new(stock.maximum_capacity_bytes, &mut checkpoint);
    native.with_source_witness(Some(dispatch.witness()), |native| {
        let admission = TaggedPackValueMutation::admit_receiving(&wire, (0, wire.len()), bank.grant());
        let (mut cursor, progress) = admission.result.unwrap().unwrap();
        bank.debit(progress, admission.work);
        let (mut denied_copy, mut body_copy_turns) = (false, 0);
        while !cursor.is_ready() {
            let grant = bank.grant();
            let quote = cursor.demands(&wire, body).unwrap();
            let work = cursor.step_work_demand(&wire, body).unwrap();
            let body_copy = ((body / 2) as u64..=(body + std::mem::size_of::<usize>()) as u64).contains(&work);
            if !denied_copy && body_copy && quote.copy_bytes >= body / 2 {
                let turn_work = work.saturating_add(semio_framework_value::ORIGINAL_INVOCATION_WORK);
                let denied = bank.native(native, RetainedCloneGrant { maximum_copy_bytes: quote.copy_bytes - 1, ..grant }, turn_work, |native, grant| {
                    cursor.step(&wire, native, body, grant)
                });
                assert_eq!((denied.result.unwrap(), denied.work), (Default::default(), 0));
                assert_eq!(cursor.demands(&wire, body).unwrap(), quote);
                assert_eq!(cursor.step_work_demand(&wire, body).unwrap(), work);
                denied_copy = true;
            }
            let before = NativeDecodeControl::transitions();
            let advance = bank.normal(native, work, |native, grant| cursor.step(&wire, native, body, grant));
            let progress = advance.result.unwrap();
            assert!(advance.work != 0 || progress != Default::default() || NativeDecodeControl::transitions() != before, "stalled at {quote:?}");
            if body_copy {
                assert!(progress.copied_bytes >= body / 2, "body copy quote {quote:?}");
                body_copy_turns += 1;
            }
        }
        let mut output = None;
        let take = cursor.take_into(&mut output, bank.grant());
        bank.debit(take.result.unwrap(), take.work);
        for _ in 0..1 << 20 {
            if cursor.terminal_is_empty() { break }
            let close = bank.close_native(native, |effect| cursor.close_step(effect));
            close.result.unwrap();
        }
        assert!(cursor.terminal_is_empty());
        assert!(denied_copy);
        assert!(body_copy_turns >= wire.len() / body);
        assert_eq!(output, Some(expected));
    });
}

#[test]
fn original_tagged_pack_value_closes_after_selected_prefixes() {
    use bank::OperationBank;
    use semio_framework_value_native_owned::OriginalSourceTurnIssuer;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🏷️tagged.json")).unwrap();
    let source: Vec<u8> = serde_json::from_value(fixture["packWire"].clone()).unwrap();
    let quantum = RetainedCloneGrant {
        maximum_items: 64,
        maximum_copy_bytes: 1 << 19,
        maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 2 << 20,
        maximum_depth: 128,
    };
    let physical = RetainedCloneGrant {
        maximum_items: 1 << 20,
        maximum_copy_bytes: 1 << 24,
        maximum_capacity_bytes: 1 << 24,
        maximum_release_bytes: 1 << 24,
        ..quantum
    };
    for prefix in fixture["cancelAfterPaidTurns"].as_array().unwrap() {
        let issuer = OriginalSourceTurnIssuer::new();
        let dispatch = issuer.issue().unwrap();
        let mut bank = OperationBank::new(quantum, physical, 1 << 20, dispatch.identity());
        let mut checkpoint = |_| true;
        let mut native = NativeDecodeControl::new(physical.maximum_capacity_bytes, &mut checkpoint);
        native.with_source_witness(Some(dispatch.witness()), |native| {
            let admission = TaggedPackValueMutation::admit_receiving(&source, (0, source.len()), bank.grant());
            let (mut cursor, progress) = admission.result.unwrap().unwrap();
            bank.debit(progress, admission.work);
            for _ in 0..prefix.as_u64().unwrap() {
                if cursor.is_ready() { break }
                let grant = bank.grant();
                let body = grant.maximum_copy_bytes;
                let quote = cursor.demands(&source, body).unwrap();
                let denied = bank.native(native, RetainedCloneGrant { maximum_items: 0, ..grant }, 0, |native, grant| {
                    cursor.step(&source, native, body, grant)
                });
                assert_eq!((denied.result.unwrap(), denied.work), (Default::default(), 0));
                assert_eq!(cursor.demands(&source, body).unwrap(), quote);
                let work = cursor.step_work_demand(&source, body).unwrap();
                bank.normal(native, work, |native, grant| cursor.step(&source, native, body, grant)).result.unwrap();
            }
            for _ in 0..4096 {
                if cursor.terminal_is_empty() { break }
                let retired = bank.close_native(native, |effect| cursor.close_step(effect));
                if let Err(error) = retired.result {
                    std::mem::forget(cursor);
                    panic!("prefix {prefix} failed original close {error:?}");
                }
            }
            assert!(cursor.terminal_is_empty(), "prefix {prefix}");
            assert_eq!(
                physical.maximum_capacity_bytes - bank.left.maximum_capacity_bytes,
                physical.maximum_release_bytes - bank.left.maximum_release_bytes,
                "prefix {prefix}",
            );
        });
    }
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive)]
struct BarePackValueMutation { text: String }

impl OpBinary for BarePackValueMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_os_pack::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(self)))
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let value = semio_os_pack::pack_rt::decode_wire_value(bytes).map_err(|error| protocol::ProtocolError::Malformed { what: "wire value", offset: 0, detail: error.to_string() })?;
        semio_framework_value::FromValue::from_value(value).map_err(|error| protocol::ProtocolError::Malformed { what: "wire value", offset: 0, detail: error.to_string() })
    }
}
crate::original_pack_value_operation_receiving!(BarePackValueMutation, raw);

#[test]
fn original_bare_pack_value_receives_the_exact_authored_body() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🏷️tagged.json")).unwrap();
    let value = BarePackValueMutation { text: fixture["text"].as_str().unwrap().into() };
    let tagged: Vec<u8> = serde_json::from_value(fixture["packWire"].clone()).unwrap();
    assert_eq!(&tagged[..3], &[1, 129, 1]);
    assert_eq!(value.encode_op().unwrap(), tagged[3..]);
    check_receiving_round_trip(&[value]).expect("raw original receiving matches the independent fixture body");
}

#[test]
fn original_tagged_field_refuses_an_underfunded_receiver_seed_then_resumes() {
    use bank::OperationBank;
    use semio_framework_value_native_owned::OriginalSourceTurnIssuer;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🏷️tagged.json")).unwrap();
    let source: Vec<u8> = serde_json::from_value(fixture["packWire"].clone()).unwrap();
    let expected = FieldTaggedPackValueMutation::Rename { text: fixture["text"].as_str().unwrap().into(), position: None, orientation: None };
    let quantum = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 65_536, maximum_release_bytes: 131_072, maximum_depth: 64 };
    let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, ..quantum };
    let issuer = OriginalSourceTurnIssuer::new();
    let dispatch = issuer.issue().unwrap();
    let mut bank = OperationBank::new(quantum, stock, 1 << 20, dispatch.identity());
    let mut checkpoint = |_| true;
    let mut native = NativeDecodeControl::new(stock.maximum_capacity_bytes, &mut checkpoint);
    native.with_source_witness(Some(dispatch.witness()), |native| {
        let admission = FieldTaggedPackValueMutation::admit_receiving(&source, (0, source.len()), bank.grant());
        let (mut cursor, progress) = admission.result.unwrap().unwrap();
        bank.debit(progress, admission.work);
        let mut denied = false;
        for _ in 0..1 << 20 {
            if cursor.is_ready() { break; }
            let grant = bank.grant();
            let quote = cursor.demands(&source, quantum.maximum_copy_bytes).unwrap();
            let work = cursor.step_work_demand(&source, quantum.maximum_copy_bytes).unwrap();
            if !denied && quote.copy_bytes > 4096 {
                let turn_work = work.saturating_add(semio_framework_value::ORIGINAL_INVOCATION_WORK);
                let turn = bank.native(native, RetainedCloneGrant { maximum_copy_bytes: 4096, ..grant }, turn_work, |native, grant| cursor.step(&source, native, quantum.maximum_copy_bytes, grant));
                assert_eq!((turn.result.unwrap(), turn.work), (Default::default(), 0));
                assert_eq!(cursor.demands(&source, quantum.maximum_copy_bytes).unwrap(), quote);
                assert_eq!(cursor.step_work_demand(&source, quantum.maximum_copy_bytes).unwrap(), work);
                denied = true;
            }
            let before = NativeDecodeControl::transitions();
            let turn = bank.normal(native, work, |native, grant| cursor.step(&source, native, quantum.maximum_copy_bytes, grant));
            let progress = turn.result.unwrap();
            assert!(turn.work != 0 || progress != Default::default() || NativeDecodeControl::transitions() != before, "stalled at {quote:?}");
        }
        assert!(denied);
        assert!(cursor.is_ready());
        let mut output = None;
        let turn = cursor.take_into(&mut output, bank.grant());
        bank.debit(turn.result.unwrap(), turn.work);
        for _ in 0..1 << 20 {
            if cursor.terminal_is_empty() { break; }
            bank.close_native(native, |effect| cursor.close_step(effect)).result.unwrap();
        }
        assert!(cursor.terminal_is_empty());
        assert_eq!(output, Some(expected));
    });
}

#[test]
fn original_tagged_pack_value_uses_authored_multiword_case() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🏷️tagged.json")).unwrap();
    let wire: Vec<u8> = serde_json::from_value(fixture["multiword"]["packWire"].clone()).unwrap();
    let text = fixture["text"].as_str().unwrap().to_string();
    let key = TaggedPackValueMutation::SetTitle { text: text.clone() };
    let field = FieldTaggedPackValueMutation::SetTitle { text };
    assert_eq!(fixture["multiword"]["variantKey"], "SetTitle");
    assert_eq!(fixture["multiword"]["variantField"], "setTitle");
    assert_eq!(key.encode_op().unwrap(), wire);
    assert_eq!(field.encode_op().unwrap(), wire);
    assert_eq!(TaggedPackValueMutation::decode_op(&wire).unwrap(), key);
    assert_eq!(FieldTaggedPackValueMutation::decode_op(&wire).unwrap(), field);
    let quantum = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 65_536, maximum_release_bytes: 131_072, maximum_depth: 64 };
    let stock = ReceivingStock { stock: RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, ..quantum }, quantum, fuel: 1 << 20 };
    assert_eq!(receive_to_completion::<TaggedPackValueMutation>(&wire, (0, wire.len()), stock).unwrap(), key);
    assert_eq!(receive_to_completion::<FieldTaggedPackValueMutation>(&wire, (0, wire.len()), stock).unwrap(), field);
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
struct AppendedLeaves {
    chunks: Vec<Vec<u8>>,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
struct AppendedOctets {
    chunks: Vec<DslValue>,
}

macro_rules! raw_operation {
    ($operation:ty) => {
        impl OpBinary for $operation {
            fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
                Ok(semio_os_pack::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(self)))
            }

            fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
                let value = semio_os_pack::pack_rt::decode_wire_value(bytes).map_err(|error| protocol::ProtocolError::Malformed { what: "appended leaves", offset: 0, detail: error.to_string() })?;
                semio_framework_value::FromValue::from_value(value).map_err(|error: ValueError| protocol::ProtocolError::Malformed { what: "appended leaves", offset: 0, detail: error.to_string() })
            }
        }
        crate::original_pack_value_operation_receiving!($operation, raw);
    };
}
raw_operation!(AppendedLeaves);
raw_operation!(AppendedOctets);

fn batched_turns_law<M>(operation: &M, law: &serde_json::Value, row: &serde_json::Value)
where
    M: OpBinary + protocol::OpBinaryReceiving + PartialEq + std::fmt::Debug,
{
    let amount = |name: &str| law["quantum"][name].as_u64().unwrap() as usize;
    let quantum = RetainedCloneGrant { maximum_items: amount("items"), maximum_copy_bytes: amount("copyBytes"), maximum_capacity_bytes: amount("capacityBytes"), maximum_release_bytes: amount("releaseBytes"), maximum_depth: amount("depth") };
    let stock = ReceivingStock { stock: RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, ..quantum }, quantum, fuel: 1 << 26 };
    let work = law["work"].as_u64().unwrap();
    let wire = operation.encode_op().unwrap();
    let oracle = M::decode_op(&wire).unwrap();
    assert_eq!(&oracle, operation);
    let (received, turns) = receive_in_turns::<M>(&wire, (0, wire.len()), stock, work, &mut |_| true).unwrap();
    assert_eq!(received, oracle, "{}", row["name"]);
    eprintln!("{}: {} wire bytes received in {turns} turns", row["name"], wire.len());
    assert!(turns <= row["maximumTurns"].as_u64().unwrap() as usize, "{}: {turns} turns", row["name"]);
    let cancel_after = law["cancelAfterTurns"].as_u64().unwrap() as usize;
    let error = receive_in_turns::<M>(&wire, (0, wire.len()), stock, work, &mut |turn| turn <= cancel_after).unwrap_err();
    assert_eq!(error.refusal_kind(), Some(ValueRefusalKind::Canceled), "{}: {error:?}", row["name"]);
}

#[test]
fn original_pack_value_receives_a_large_operation_in_a_bounded_number_of_turns() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🧺️batched-turns.json")).unwrap();
    for row in law["operations"].as_array().unwrap() {
        let leaves = row["leaves"].as_u64().unwrap() as usize;
        let length = row["leafBytes"].as_u64().unwrap() as usize;
        let leaf = |rank: usize| (0..length).map(|index| (index * 31 + rank * 7) as u8).collect::<Vec<u8>>();
        match row["payload"].as_str().unwrap() {
            "numbers" => batched_turns_law(&AppendedLeaves { chunks: (0..leaves).map(leaf).collect() }, &law, row),
            "octets" => batched_turns_law(&AppendedOctets { chunks: (0..leaves).map(|rank| DslValue::Bytes(leaf(rank))).collect() }, &law, row),
            other => panic!("unknown payload {other}"),
        }
    }
}

/// 🧺️ A typed operation received in batches is the one received step by step and the one of the plain decoder, in a fraction of the turns.
#[test]
fn original_tagged_pack_value_binds_its_typed_fields_in_batches() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🧺️batched-turns.json")).unwrap();
    let amount = |name: &str| law["quantum"][name].as_u64().unwrap() as usize;
    let quantum = RetainedCloneGrant { maximum_items: amount("items"), maximum_copy_bytes: amount("copyBytes"), maximum_capacity_bytes: amount("capacityBytes"), maximum_release_bytes: amount("releaseBytes"), maximum_depth: amount("depth") };
    let stock = || ReceivingStock { stock: RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, ..quantum }, quantum, fuel: 1 << 26 };
    let operation = FieldTaggedPackValueMutation::Rename { text: "view".into(), position: Some([1.5, -2.0, 3.0]), orientation: Some([0.0, 0.0, 0.0, 1.0]) };
    let wire = operation.encode_op().unwrap();
    let oracle = FieldTaggedPackValueMutation::decode_op(&wire).unwrap();
    let (stepped, steps) = receive_in_turns::<FieldTaggedPackValueMutation>(&wire, (0, wire.len()), stock(), 0, &mut |_| true).unwrap();
    let (batched, turns) = receive_in_turns::<FieldTaggedPackValueMutation>(&wire, (0, wire.len()), stock(), law["work"].as_u64().unwrap(), &mut |_| true).unwrap();
    assert_eq!((&stepped, &batched), (&oracle, &oracle));
    assert!(turns * law["taggedSpeedup"].as_u64().unwrap() as usize <= steps, "{turns} batched turns against {steps} steps");
}
