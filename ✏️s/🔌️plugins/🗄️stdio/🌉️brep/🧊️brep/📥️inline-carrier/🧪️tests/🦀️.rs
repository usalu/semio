//! 🧪️ Language-neutral cases for incremental source claim capture.
use super::*;
use semio_framework_value::{AuthoringWallet, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, ValueError, ValueRefusalKind};

fn carrier(id: &[u8]) -> Vec<u8> {
    let mut bytes = b"SBRP\x01\x02\x02".to_vec();
    bytes.extend_from_slice(&(id.len() as u16).to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(id);
    bytes.push(42);
    bytes
}

#[test]
fn inline_header_keeps_the_pack_limit_as_a_typed_cause() {
    let mut bytes = b"SBRP\x01\x02\x02".to_vec();
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&4097u32.to_le_bytes());
    bytes.push(b'a');
    bytes.resize(SOURCE_CARRIER_HEADER_BYTES + 1 + 4097, 42);
    assert_eq!(parse_inline_header(&bytes), Err(InlineCarrierRefusal::PackLimit { bytes: 4097, maximum: 4096 }));
    assert_eq!(parse_inline_carrier(&bytes), Err(InlineCarrierRefusal::PackLimit { bytes: 4097, maximum: 4096 }));
    bytes.pop();
    assert_eq!(parse_inline_header(&bytes), Err(InlineCarrierRefusal::Invalid));
}

fn grant(copy: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: 8192, maximum_release_bytes: 8192, maximum_depth: 8 }
}

fn wallet() -> AuthoringWallet { AuthoringWallet::new(RetainedCloneGrant { maximum_items: 1 << 20, ..grant(1 << 20) }, 1 << 20) }

fn start(bytes: &[u8], wallet: &mut AuthoringWallet) -> ClaimCapture {
    let (turn, _) = wallet.run_settled(grant(8192), 1, |effect| {
        let result = ClaimCapture::start(bytes, 7, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    }).unwrap().unwrap();
    let (capture, progress) = turn.result.unwrap();
    wallet.post(progress).unwrap();
    capture.unwrap()
}

fn step(capture: &mut ClaimCapture, source: &[u8], revision: u64, wallet: &mut AuthoringWallet, copy: usize, fuel: u64) -> Result<RetainedCloneProgress, ValueError> {
    let (turn, _) = wallet.run_settled(grant(copy), fuel, |effect| {
        let result = capture.step(source, revision, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    }).unwrap().unwrap();
    let progress = turn.result?;
    wallet.post(progress)?;
    Ok(progress)
}

#[test]
fn exact_bounded_batches_and_scalar_grants() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let overhead = 2 * std::mem::size_of::<usize>() + 1;
    for row in fixture["valid"].as_array().unwrap() {
        let id = row["scalar"].as_str().unwrap().repeat(row["count"].as_u64().unwrap() as usize);
        let source = carrier(id.as_bytes());
        let mut wallet = wallet();
        let mut capture = start(&source, &mut wallet);
        let mut batches = Vec::new();
        while !capture.ready() {
            let before = wallet.remaining_work();
            let progress = step(&mut capture, &source, 7, &mut wallet, 8192, 64).unwrap();
            assert_eq!(progress.copied_items, 1);
            assert_eq!(before - wallet.remaining_work(), ((progress.copied_bytes - overhead) / row["scalar"].as_str().unwrap().len()) as u128);
            batches.push(progress.copied_bytes - overhead);
        }
        assert_eq!(batches, row["turnBytes"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize).collect::<Vec<_>>());
        assert_eq!(capture.claim.as_ref().unwrap().source_id(), id);
    }
    let source = carrier("a😀z".as_bytes());
    let mut wallet = wallet();
    let mut capture = start(&source, &mut wallet);
    assert_eq!(step(&mut capture, &source, 7, &mut wallet, overhead + 3, 64).unwrap().copied_bytes, overhead + 1);
    assert_eq!(step(&mut capture, &source, 7, &mut wallet, overhead + 3, 64).unwrap().copied_items, 0);
    assert_eq!(step(&mut capture, &source, 7, &mut wallet, overhead + 4, 1).unwrap().copied_bytes, overhead + 4);
    assert_eq!(step(&mut capture, &source, 7, &mut wallet, overhead + 1, 1).unwrap().copied_bytes, overhead + 1);
    assert!(capture.ready());
    assert_eq!(capture.claim.as_ref().unwrap().source_id(), "a😀z");
    let mixed = carrier(format!("{}😀", "a".repeat(63)).as_bytes());
    let mut capture = start(&mixed, &mut wallet);
    assert_eq!(step(&mut capture, &mixed, 7, &mut wallet, 8192, 64).unwrap().copied_bytes, overhead + 63);
    assert_eq!(step(&mut capture, &mixed, 7, &mut wallet, 8192, 1).unwrap().copied_bytes, overhead + 4);
    assert!(capture.ready());
    let source = carrier(&[b'a', 0xff]);
    let mut capture = start(&source, &mut wallet);
    assert_eq!(step(&mut capture, &source, 7, &mut wallet, 8192, 1).unwrap().copied_bytes, overhead + 1);
    assert_eq!(step(&mut capture, &source, 7, &mut wallet, 8192, 1).unwrap_err().kind, ValueRefusalKind::InvalidValue);
}

#[test]
fn malformed_claims_are_values_and_owner_changes_are_invariants() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut cases = fixture["invalid"].as_array().unwrap().iter().map(|row| row["bytes"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect::<Vec<_>>()).collect::<Vec<_>>();
    cases.push(vec![b'a'; 257]);
    for id in cases {
        let source = carrier(&id);
        let mut wallet = wallet();
        let mut capture = start(&source, &mut wallet);
        let error = loop {
            match step(&mut capture, &source, 7, &mut wallet, 8192, 64) {
                Err(error) => break error,
                Ok(_) => assert!(!capture.ready()),
            }
        };
        assert_eq!(error.kind, ValueRefusalKind::InvalidValue);
    }
    let source = carrier(b"ok");
    let other = source.clone();
    let mut wallet = wallet();
    let mut capture = start(&source, &mut wallet);
    assert_eq!(step(&mut capture, &source, 8, &mut wallet, 8192, 64).unwrap_err().kind, ValueRefusalKind::InvariantViolated);
    assert_eq!(step(&mut capture, &other, 7, &mut wallet, 8192, 64).unwrap_err().kind, ValueRefusalKind::InvariantViolated);
}
