use super::*;
use semio_framework_actor::retained_turn::OriginalActorTurnWork;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};

fn bytes(maximum_copy_bytes: usize) -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: 10,
        maximum_copy_bytes,
        maximum_capacity_bytes: 4096,
        maximum_release_bytes: 4096,
        maximum_depth: 8,
    }
}

#[test]
fn original_range_receipt_requires_a_narrow_checkout() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("original-range-receipt.json")).unwrap();
    let issued = RetainedTurnInput { operation: 19, generation: 1, epoch: 4, grant: bytes(1000), work: OriginalActorTurnWork {
        clock_binding: 3, absolute_deadline_us: 2000, fuel: 200,
    }};
    for row in contract["cases"].as_array().unwrap() {
        let field = |key: &str, fallback| row[key].as_u64().unwrap_or(fallback);
        let checkout = RetainedTurnInput {
            operation: field("operation", 19),
            generation: field("generation", 1),
            epoch: field("epoch", 4),
            grant: bytes(field("checkoutBytes", 800) as usize),
            work: OriginalActorTurnWork {
                clock_binding: field("clock", 3),
                absolute_deadline_us: field("sourceDeadline", 2000),
                fuel: 100,
            },
        };
        let packet = RangeReceiving {
            input: checkout,
            remaining: bytes(field("receiverBytes", 600) as usize),
            fuel: field("receiverFuel", 90),
            deadline_us: field("deadline", 2000),
            sequence: field("sequence", 1),
            spent: RetainedCloneProgress { copied_bytes: field("spentBytes", 200) as usize, ..Default::default() },
            spent_work: 10,
        };
        assert_eq!(packet.validate(issued).is_ok(), row["accepted"].as_bool().unwrap(), "{row}");
    }
}

#[test]
fn native_range_wire_requires_canonical_bounds_and_preserves_its_owner() {
    let law: serde_json::Value = serde_json::from_str(include_str!("original-range-offer.json")).unwrap();
    let input = RetainedTurnInput { operation: 19, generation: 1, epoch: 4, grant: bytes(1000), work: OriginalActorTurnWork { clock_binding: 3, absolute_deadline_us: 2000, fuel: 200 } };
    for row in law["cases"].as_array().unwrap() {
        let mut wire = [0; 156];
        wire[0..8].copy_from_slice(&7u64.to_le_bytes());
        wire[8..16].copy_from_slice(&9u64.to_le_bytes());
        wire[16..24].copy_from_slice(&3u64.to_le_bytes());
        wire[64..68].copy_from_slice(&4u32.to_le_bytes());
        wire[68] = 12;
        wire[69..81].copy_from_slice(b"semio-blob:x");
        match row["id"].as_str().unwrap() {
            "zero-length" => wire[64..68].copy_from_slice(&0u32.to_le_bytes()),
            "overrun" => wire[56..64].copy_from_slice(&u64::MAX.to_le_bytes()),
            "bad-url-length" => wire[68] = 88,
            "nonzero-padding" => wire[155] = 1,
            "bad-utf8" => wire[80] = 255,
            _ => {}
        }
        let outcome = ShardOutcome::OriginalRange { actor: 7, input, retained_policy: bytes(600), work_fuel: 90, deadline_us: 2000, receiving_sequence: 1, source_spent: RetainedCloneProgress { copied_bytes: 200, ..Default::default() }, source_work_units_spent: 10, bytes: wire };
        let checked = OriginalRangeOffer::checked(input, outcome.clone());
        assert_eq!(checked.is_ok(), row["valid"].as_bool().unwrap(), "{row}");
        if let Err(returned) = checked { assert_eq!(returned, outcome); }
    }
}
