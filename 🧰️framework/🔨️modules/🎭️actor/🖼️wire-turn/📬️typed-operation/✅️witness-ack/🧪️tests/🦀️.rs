use super::*;

fn fixture(value: &serde_json::Value) -> Option<WitnessAckFrame> {
    fn decimal(value: &serde_json::Value) -> Option<u64> {
        let text = value.as_str()?;
        let number = text.parse::<u64>().ok()?;
        (number.to_string() == text).then_some(number)
    }
    let phase = match value["phase"].as_str()? {
        "request" => WitnessAckPhase::Request,
        "result" => WitnessAckPhase::Result,
        "accepted" => WitnessAckPhase::Accepted,
        "settled" => WitnessAckPhase::Settled,
        "release" => WitnessAckPhase::Release,
        _ => return None,
    };
    let outcome = match &value["outcome"] {
        serde_json::Value::Null => None,
        value => Some(match value.as_str()? {
            "pending" => WitnessAckOutcome::Pending,
            "refused" => WitnessAckOutcome::Refused,
            "applied" => WitnessAckOutcome::Applied,
            _ => return None,
        }),
    };
    let frame = WitnessAckFrame {
        phase, outcome,
        token: super::super::TypedOperationResultToken {
            receiver: value["receiver"].as_u64()?.try_into().ok()?,
            operation: decimal(&value["operationId"])?,
            generation: decimal(&value["tokenGeneration"])?,
            sequence: value["sequence"].as_u64()?.try_into().ok()?,
            attempt: value["attempt"].as_u64()?.try_into().ok()?,
        },
        admission_generation: decimal(&value["admissionGeneration"])?,
        request_id: decimal(&value["requestId"])?,
    };
    frame.encode().map(|_| frame)
}

/// 🧪️ The shared cases and independently packed bytes fix the closed framing law.
#[test]
fn witness_ack_neutral_cases_and_exact_bytes() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for value in cases["valid"].as_array().unwrap() {
        let frame = fixture(value).unwrap();
        assert_eq!(decode(&frame.encode().unwrap()), Some(frame));
    }
    for value in cases["rejected"].as_array().unwrap() {
        assert!(fixture(value).is_none());
    }
    let frame = fixture(&cases["valid"][0]).unwrap();
    let bytes = frame.encode().unwrap();
    assert_eq!(&bytes[WITNESS_ACK_MAGIC.len()..], &[0,0,3,0,0,0,17,0,0,0,0,0,0,0,99,0,0,0,0,0,0,0,2,0,0,0,1,4,0,0,0,0,0,0,0,7,0,0,0,0,0,0,0]);
    assert!(decode(&bytes[..bytes.len()-1]).is_none());
    for (offset, bad) in [(0, 5), (1, 4)] {
        let mut malformed = bytes;
        malformed[WITNESS_ACK_MAGIC.len() + offset] = bad;
        assert!(decode(&malformed).is_none());
    }
    let mut invalid = bytes;
    invalid[WITNESS_ACK_MAGIC.len()+35..].fill(0);
    assert!(decode(&invalid).is_none());
}
