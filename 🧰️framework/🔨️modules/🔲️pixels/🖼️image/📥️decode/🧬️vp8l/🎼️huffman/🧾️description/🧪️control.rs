//! 🧪️ Detached description control follows the neutral simple-code fixture.
use super::*;
use semio_framework_value::{paged::PagedBytes, retained_clone::AuthoringWallet, RetainedCloneGrant};

#[test]
fn simple_control_preserves_paid_frontier() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️simple-prefix.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 8, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 8192, maximum_depth: 64 };
    let mut wallet = AuthoringWallet::new(grant, 1_000_000);
    for row in fixture["valid"].as_array().unwrap() {
        let bits = row["bits"].as_array().unwrap(); let mut bytes = vec![0u8; (bits.len() + 8) / 8]; bytes[0] = 1;
        for (index, bit) in bits.iter().enumerate() { let at = index + 1; bytes[at / 8] |= (bit.as_u64().unwrap() as u8) << (at % 8); }
        let mut source = PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
        {
            let alphabet = row["alphabet"].as_u64().unwrap() as u16;
            let (mut owner, _) = wallet.run(grant, 1, |effect| DescriptionControl::admit(&source, 0, bits.len() + 1, alphabet, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            while owner.outcome().is_none() {
                let (_, work, items) = owner.demand(&source).unwrap(); assert!(work <= 64);
                let before = owner.frontier(); let denied = RetainedCloneGrant { maximum_items: items - 1, ..grant };
                assert!(wallet.run(denied, work, |effect| owner.advance(&source, false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none()); assert_eq!(owner.frontier(), before);
                wallet.run(grant, work, |effect| owner.advance(&source, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            }
            let ControlOutput::Simple { code, next } = owner.outcome().unwrap().unwrap() else { panic!("expected simple code") };
            assert_eq!(next, bits.len() + 1); assert_eq!(u64::from(code.first), row["symbols"][0].as_u64().unwrap());
        }
        while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
    }
}

#[test]
fn normal_control_matches_neutral_meta_lengths() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️normal-roster.json")).unwrap();
    let row = &fixture["valid"][0]; let hex = row["payload_hex"].as_str().unwrap();
    let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    let mut source = PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 8, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 8192, maximum_depth: 64 };
    let mut wallet = AuthoringWallet::new(grant, 1_000_000);
    {
        let start = row["start_bit"].as_u64().unwrap() as usize - 1; let end = row["end_bit"].as_u64().unwrap() as usize;
        let (mut owner, _) = wallet.run(grant, 1, |effect| DescriptionControl::admit(&source, start, end, row["alphabet"].as_u64().unwrap() as u16, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        while owner.outcome().is_none() { let (_, work, _) = owner.demand(&source).unwrap(); assert!(work <= 64); wallet.run(grant, work, |effect| owner.advance(&source, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        let ControlOutput::Normal { lengths, max_tokens, next } = owner.outcome().unwrap().unwrap() else { panic!("expected normal code") };
        let expected: Vec<u8> = serde_json::from_value(row["meta_lengths"].clone()).unwrap();
        assert_eq!(lengths.as_slice(), expected.as_slice()); assert_eq!(max_tokens, row["max_tokens"].as_u64().unwrap() as usize); assert_eq!(next, row["end_prelude"].as_u64().unwrap() as usize);
    }
    while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
}
