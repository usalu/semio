//! 🧪️ Exact byte corpus and paid cancellation prefixes for the bounded byte receiver.
use super::*;
use semio_framework_dsl_record::receiving::owned::ByteVectorReceiving;

#[test]
fn byte_vector_receives_original_bytes_and_closes_cancelled_frontiers() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let period = fixture["period"].as_u64().unwrap() as usize;
    for row in fixture["cases"].as_array().unwrap() {
        let length = row["length"].as_u64().unwrap() as usize;
        let expected: Vec<u8> = (0..length).map(|index| (index % period) as u8).collect();
        let cuts: &[Option<usize>] = if length > 4096 { &[None, Some(2), Some(5)] } else { &[None, Some(0), Some(1), Some(2), Some(3), Some(5), Some(9)] };
        for cut in cuts {
            let input = FieldValue::Bytes64(semio_framework_value::paged::PagedBytes::try_from_slice(&expected).unwrap());
            let mut bank = EffectBank::new(Wallet::from_profile(&serde_json::json!({
                "items": 10000000, "copyBytes": 134217728, "capacityBytes": 134217728,
                "releaseBytes": 134217728, "depth": 64, "fuel": 16777216
            })));
            let received = receive(ByteVectorReceiving::default(), input, &mut bank, *cut, |actual| assert_eq!(actual, &expected));
            if cut.is_none() { assert!(received); }
        }
    }
}

