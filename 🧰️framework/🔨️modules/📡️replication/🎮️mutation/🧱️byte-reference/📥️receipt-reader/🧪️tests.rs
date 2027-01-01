//! 🧪️ Incremental byte verifier against independently hashed vectors.
use super::*;
use crate::{parse_address_text, ByteTreeKind};

#[test]
fn incremental_verifier_never_exposes_unverified_input() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️vectors.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let size = row["size"].as_u64().unwrap() as usize;
        let data: Vec<u8> = (0..size).map(|i| ((i * 31 + 17) % 251) as u8).collect();
        let link = ByteTreeLink { hash: parse_address_text(row["hash"].as_str().unwrap()).unwrap(), kind: ByteTreeKind::Chunk { bytes: size as u32 } };
        let mut core = VerifierCore::new(link).unwrap();
        let mut offset = 0;
        while offset < size {
            assert!(core.verified().is_none());
            let used = core.append(&data[offset..]);
            assert!(used > 0 && used <= TURN_BYTES);
            offset += used;
        }
        assert!(core.verified().is_none());
        assert!(core.finish().unwrap());
        assert_eq!(core.verified().unwrap(), data);
        let mut bad = VerifierCore::new(link).unwrap();
        let mut changed = data.clone();
        changed[0] ^= 1;
        let mut at = 0;
        while at < size { at += bad.append(&changed[at..]); }
        assert!(!bad.finish().unwrap());
        assert!(bad.verified().is_none());
    }
}

#[test]
fn incremental_verifier_checks_blob_shape_and_completion() {
    let invalid = ByteTreeLink { hash: [0; 32], kind: ByteTreeKind::Chunk { bytes: (BYTE_CHUNK_BYTES + 1) as u32 } };
    assert!(VerifierCore::new(invalid).is_err());
    let invalid = ByteTreeLink { hash: [0; 32], kind: ByteTreeKind::Node { level: 0, byte_size: 1 } };
    assert!(VerifierCore::new(invalid).is_err());
    let link = ByteTreeLink { hash: [0; 32], kind: ByteTreeKind::Chunk { bytes: 2 } };
    let mut core = VerifierCore::new(link).unwrap();
    assert_eq!(core.append(&[1]), 1);
    assert!(core.finish().is_err());
    assert!(core.verified().is_none());
}

#[test]
fn verifier_uses_the_original_source_turn_and_refuses_a_foreign_one() {
    use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    use semio_framework_value_clone_source_testing::FixtureSource;
    fn grant(d: RetirementDemand) -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }
    }
    fn invoke<T>(
        source: &mut FixtureSource<u64>, d: RetirementDemand, work: u64,
        operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<(T, RetainedCloneProgress), ValueError>,
    ) -> Result<T, ValueError> {
        source.with_bank(|_, bank| {
            let g = grant(d);
            let mut answer = None;
            let (poll, _) = bank.run_with_source(g, work, |effect, _| {
                let before = effect.performed_work();
                let result = operation(effect);
                let progress = result.as_ref().map(|(_, p)| *p).unwrap_or_default();
                answer = Some(result.map(|(value, _)| value));
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok::<_, ValueError>(progress), work: effect.performed_work() - before })
            });
            let RetainedWorkPoll::Complete(turn) = poll else { panic!("fixture action pending") };
            let progress = turn.result.unwrap();
            if bank.take_admitted() == Some(true) { bank.post(progress, g, (0, 0)); }
            answer.unwrap()
        }).unwrap()
    }
    let law: serde_json::Value = serde_json::from_str(include_str!("🧪️handoff.json")).unwrap();
    let events = law["events"].as_array().unwrap();
    let from = law["from"].as_u64().unwrap() as usize;
    let to = law["to"].as_u64().unwrap() as usize;
    let bytes: Vec<u8> = (0..law["size"].as_u64().unwrap() as usize).map(|i| ((i * 31 + 17) % 251) as u8).collect();
    assert_eq!(crate::address_text(semio_framework_hash::hash(&bytes[from..to]).as_bytes()), law["outputHash"].as_str().unwrap());
    let link = ByteTreeLink { hash: *semio_framework_hash::hash(&bytes).as_bytes(), kind: ByteTreeKind::Chunk { bytes: bytes.len() as u32 } };
    let mut source = FixtureSource::from_owner(7u64);
    let mut foreign = FixtureSource::from_owner(9u64);
    let (d, work) = ByteTreeReceiptVerifier::admission_quote();
    let mut verifier = invoke(&mut source, d, work, |effect| ByteTreeReceiptVerifier::admit(link, effect)).unwrap().unwrap();
    let q = verifier.quote(bytes.len());
    assert!(invoke(&mut foreign, q.demand, q.work, |effect| verifier.step(&bytes, effect)).is_err());
    assert_eq!(invoke(&mut source, RetirementDemand::default(), 0, |effect| verifier.step(&bytes, effect)).unwrap(), 0);
    let mut excessive = bytes.clone();
    excessive.push(0);
    assert_eq!(verifier.quote(excessive.len()).action, ByteTreeVerifyAction::InvalidInput);
    assert!(invoke(&mut source, RetirementDemand::default(), 0, |effect| verifier.step(&excessive, effect)).is_err());
    assert!(verifier.verified().is_none());
    let mut offset = 0;
    while offset < bytes.len() {
        let q = verifier.quote(bytes.len() - offset);
        let used = invoke(&mut source, q.demand, q.work, |effect| verifier.step(&bytes[offset..], effect)).unwrap();
        assert!(used > 0 && used <= TURN_BYTES);
        offset += used;
    }
    let q = verifier.quote(0);
    assert_eq!(q.action, ByteTreeVerifyAction::Finalize);
    assert_eq!(invoke(&mut source, q.demand, q.work, |effect| verifier.step(&[], effect)).unwrap(), 0);
    assert_eq!(verifier.verified().unwrap(), bytes);
    let file = crate::ByteReference { root: link.hash, byte_size: bytes.len() as u64 };
    let wrong = crate::ByteReference { root: [0; 32], byte_size: bytes.len() as u64 };
    let foreign_reader = crate::ByteTreeBoundedReader::range(&wrong, from as u64, to as u64).unwrap();
    assert!(verifier.handoff_quote(&foreign_reader).is_err());
    let mut reader = crate::ByteTreeBoundedReader::range(&file, from as u64, to as u64).unwrap();
    let denied = invoke(&mut source, RetirementDemand::default(), 0, |effect| verifier.prepare_handoff(&mut reader, effect)).unwrap();
    assert_eq!(denied.is_some(), events[0]["staged"].as_bool().unwrap());
    drop(denied);
    assert_eq!(reader.next(), Some(link));
    let (d, work) = verifier.handoff_quote(&reader).unwrap();
    let first = invoke(&mut source, d, work, |effect| verifier.prepare_handoff(&mut reader, effect)).unwrap();
    assert_eq!(first.is_some(), events[1]["staged"].as_bool().unwrap());
    drop(first);
    assert!(!events[2]["staged"].as_bool().unwrap());
    assert_eq!(reader.next(), Some(link));
    let mut stage = invoke(&mut source, d, work, |effect| verifier.prepare_handoff(&mut reader, effect)).unwrap().unwrap();
    assert_eq!(stage.output().unwrap(), &bytes[from..to]);
    assert_eq!(!invoke(&mut source, RetirementDemand::default(), 0, |effect| stage.commit(effect)).unwrap(), events[4]["staged"].as_bool().unwrap());
    assert_eq!(stage.output().unwrap(), &bytes[from..to]);
    let (d, work) = stage.commit_quote();
    assert_eq!(invoke(&mut foreign, d, work, |effect| stage.commit(effect)).is_err(), events[5]["staged"].as_bool().unwrap());
    assert_eq!(stage.output().unwrap(), &bytes[from..to]);
    assert!(invoke(&mut source, d, work, |effect| stage.commit(effect)).unwrap());
    drop(stage);
    assert_eq!(reader.next().is_none() as u64, events[6]["cursor"].as_u64().unwrap());
    assert_eq!(ByteTreeReceiptVerifier::expected_len(&link).unwrap(), bytes.len());

    let left = vec![17; BYTE_CHUNK_BYTES];
    let right = vec![29];
    let left_hash = *semio_framework_hash::hash(&left).as_bytes();
    let right_hash = *semio_framework_hash::hash(&right).as_bytes();
    let node = [left_hash.as_slice(), right_hash.as_slice()].concat();
    let file = crate::ByteReference { root: *semio_framework_hash::hash(&node).as_bytes(), byte_size: (BYTE_CHUNK_BYTES + 1) as u64 };
    let node_link = crate::byte_link(&file).unwrap();
    assert_eq!(ByteTreeReceiptVerifier::expected_len(&node_link).unwrap(), node.len());
    let (d, work) = ByteTreeReceiptVerifier::admission_quote();
    let mut node_verifier = invoke(&mut source, d, work, |effect| ByteTreeReceiptVerifier::admit(node_link, effect)).unwrap().unwrap();
    let q = node_verifier.quote(node.len());
    assert_eq!(invoke(&mut source, q.demand, q.work, |effect| node_verifier.step(&node, effect)).unwrap(), node.len());
    let q = node_verifier.quote(0);
    invoke(&mut source, q.demand, q.work, |effect| node_verifier.step(&[], effect)).unwrap();
    let mut node_reader = crate::ByteTreeBoundedReader::range(&file, (BYTE_CHUNK_BYTES - 1) as u64, file.byte_size).unwrap();
    let (d, work) = node_verifier.handoff_quote(&node_reader).unwrap();
    let mut node_stage = invoke(&mut source, d, work, |effect| node_verifier.prepare_handoff(&mut node_reader, effect)).unwrap().unwrap();
    assert!(node_stage.output().is_none());
    let (d, work) = node_stage.commit_quote();
    assert!(invoke(&mut source, d, work, |effect| node_stage.commit(effect)).unwrap());
    drop(node_stage);
    assert_eq!(node_reader.next().unwrap().hash, left_hash);
}

#[test]
fn incremental_verifier_checks_node_lengths_before_hashing() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️vectors.json")).unwrap();
    for row in rows.as_array().unwrap().iter().filter(|row| row["size"].as_u64().unwrap() % 32 == 0) {
        let size = row["size"].as_u64().unwrap() as usize;
        let bytes: Vec<u8> = (0..size).map(|i| ((i * 31 + 17) % 251) as u8).collect();
        let link = ByteTreeLink { hash: parse_address_text(row["hash"].as_str().unwrap()).unwrap(), kind: ByteTreeKind::Node { level: 1, byte_size: (size as u64 / 32) * BYTE_CHUNK_BYTES as u64 } };
        let mut core = VerifierCore::new(link).unwrap();
        let mut at = 0;
        while at < size { at += core.append(&bytes[at..]); }
        assert!(core.finish().unwrap());
        assert_eq!(core.verified().unwrap(), bytes);
    }
}
