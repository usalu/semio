use original_json_driver::OriginalJsonPacketDriver;
use original_json_header_key::HeaderKey;
use original_json_lead::LeadKind;
use original_json_octets::Bytes;
use original_json_turn::OriginalJsonTurn;
use original_json_value::span_batch::{OriginalSpanBatch, SpanBatchAppend};

fn exercise(cells: &str, expected: &[(usize, usize, LeadKind, Option<u64>)], cancel_prepared: bool) {
    const PREFIX: &str = "{\"cells\":";
    let wire = format!("{PREFIX}{cells}}}").into_bytes();
    let issuer = 1_u8;
    let alien = 2_u8;
    let source = Bytes::new(&wire, 7, &issuer);
    let reference = RetainedCloneRef { value: wire.as_slice(), lease: 1 };
    let other_reference = RetainedCloneRef { value: wire.as_slice(), lease: 2 };
    let mut budget = effect(&issuer, true);
    let turn = OriginalJsonTurn::borrow(&source, reference, &budget).unwrap();
    let other_turn = OriginalJsonTurn::borrow(&source, other_reference, &budget).unwrap();
    let mut packet = None;
    OriginalJsonPacketDriver::receive(turn, 0, 16, &mut packet, &mut budget).result.unwrap();
    let mut packet = packet.unwrap();
    let parent = loop {
        if let Some(span) = packet.issued_field(turn, HeaderKey::Cells, &budget).unwrap() {
            break span;
        }
        let mut next = effect(&issuer, true);
        packet.advance(turn, &mut next).result.unwrap();
    };
    let mut archive = None;
    assert!(matches!(OriginalSpanBatch::<_, 16_384>::receive(&parent, turn, &mut archive, &mut effect(&issuer, false)).result,
        Ok(RetainedCloneStep::Progress(_))));
    assert!(archive.is_none());
    OriginalSpanBatch::receive(&parent, turn, &mut archive, &mut effect(&issuer, true)).result.unwrap();
    let mut sequence = None;
    OriginalJsonPacketDriver::receive_sequence(turn, &parent, 16, &mut sequence, &mut effect(&issuer, true)).result.unwrap();
    let mut sequence = sequence.unwrap();
    let archive_ref = archive.as_mut().unwrap();
    'sequence: for (ordinal, &(start, end, kind, bits)) in expected.iter().enumerate() {
        let span = loop {
            let quote = effect(&issuer, true);
            if let Some((span, actual)) = sequence.sequence_item(turn, &quote).unwrap() {
                assert_eq!(actual, ordinal);
                break span;
            }
            sequence.advance(turn, &mut effect(&issuer, true)).result.unwrap();
        };
        let reads_before = READS.load(Ordering::Relaxed);
        assert!(archive_ref.append(ordinal, span, other_turn, &mut effect(&issuer, true)).result.is_err());
        assert!(archive_ref.append(ordinal, span, turn, &mut effect(&alien, true)).result.is_err());
        assert!(matches!(archive_ref.append(ordinal, span, turn, &mut effect(&issuer, false)).result,
            Ok(SpanBatchAppend::Pending)));
        loop {
            let result = archive_ref.append(ordinal, span, turn, &mut effect(&issuer, true)).result.unwrap();
            match result {
                SpanBatchAppend::Occupied { ordinal: actual, .. } => {
                    assert_eq!(actual, ordinal);
                    break;
                }
                SpanBatchAppend::Prepared(progress) if cancel_prepared => {
                    assert_eq!(progress.retained_capacity_bytes, 16_384 * 16);
                    assert!(archive_ref.get(ordinal, turn, &mut effect(&issuer, true)).result.is_err());
                    assert!(sequence.sequence_item(turn, &effect(&issuer, true)).unwrap().is_some());
                    break 'sequence;
                }
                _ => {}
            }
        }
        assert!(archive_ref.append(ordinal, span, turn, &mut effect(&issuer, true)).result.is_err());
        let denied = archive_ref.get(ordinal, turn, &mut effect(&issuer, false));
        assert_eq!(denied.work, 0);
        assert!(denied.result.unwrap().0.is_none());
        let retained = archive_ref.get(ordinal, turn, &mut effect(&issuer, true)).result.unwrap().0.unwrap();
        assert_eq!((retained.start(), retained.end(), retained.kind(), retained.finite_number().map(f64::to_bits)),
            (start + PREFIX.len(), end + PREFIX.len(), kind, bits));
        assert_eq!(READS.load(Ordering::Relaxed), reads_before);
        sequence.acknowledge_sequence_item(turn, &mut effect(&issuer, true)).result.unwrap();
    }
    assert!(OriginalSpanBatch::close(&mut archive, other_turn, &mut effect(&issuer, true)).result.is_err());
    let refused = OriginalSpanBatch::close(&mut archive, turn, &mut effect(&issuer, false));
    assert_eq!(refused.work, 0);
    for _ in 0..expected.len() + 4 {
        OriginalSpanBatch::close(&mut archive, turn, &mut effect(&issuer, true)).result.unwrap();
        if archive.is_none() {
            break;
        }
    }
    assert!(archive.is_none(), "compact span archive retirement did not finish");
    for driver in [sequence, packet] {
        let mut driver = Some(driver);
        for _ in 0..1024 {
            OriginalJsonPacketDriver::close(turn, &mut driver, &mut effect(&issuer, true)).result.unwrap();
            if driver.is_none() {
                break;
            }
        }
        assert!(driver.is_none(), "scanner retirement did not finish");
    }
}
