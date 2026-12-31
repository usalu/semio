use semio_framework_value_clone_source_testing::drive::drive;
use super::*;
use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
use semio_os_spr::{CausalPayload, TransactionRef, atomic_group::{AtomicBackboneSender, AtomicBackbonePart, AtomicBackboneSections}};

const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };

fn funded<R>(operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> R {
    AuthoringWallet::new(GRANT, 1 << 20).run_invoked(GRANT, 1 << 20, |outer| {
        let mut effect = outer.reborrow(GRANT, 1 << 20).unwrap(); operation(&mut effect)
    }).unwrap().unwrap().output
}

fn with_verified(bytes: &[u8], run: impl FnOnce(&VerifiedAtomicBackbone<'_>)) {
    let source = CausalPayload::try_from_slice(bytes).unwrap();
    let mut sender = AtomicBackboneSender::begin(&source).unwrap();
    let mut frame = None;
    for _ in 0..10000 { if frame.is_some() { break; } funded(|effect| sender.advance(&source, &mut frame, effect)).unwrap(); }
    let frame = frame.expect("one-frame fixture");
    assert!(sender.terminal_is_empty());
    let part = AtomicBackbonePart::parse(&frame).unwrap().0;
    let mut original = Some(CausalPayload::try_from_slice(&frame).unwrap());
    let mut sections = Box::new(AtomicBackboneSections::new(part.key).unwrap());
    while original.is_some() { funded(|effect| sections.admit(part, &mut original, effect)).unwrap(); }
    let mut digest = sections.complete().unwrap();
    let verified = loop { if let Some(value) = funded(|effect| digest.advance(&sections, 4096, effect)).unwrap().0 { break value; } };
    run(&verified);
    for _ in 0..100000 { if sections.terminal_is_empty() { break; } drive(GRANT, 1 << 20, |effect| sections.close(4096, effect)).result.unwrap(); }
    assert!(sections.terminal_is_empty());
}

fn sample() -> MutationEnvelope {
    let hex = include_str!("../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🛫️native/📬️.hex").trim();
    let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    semio_os_spr::decode_envelopes(&bytes).unwrap().remove(0)
}

#[test]
fn sealed_rows_obey_the_shared_provenance_fixture_and_retire() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️atomic-accumulator.json")).unwrap();
    for case in fixture.as_array().unwrap() {
        let mut rows = Vec::new();
        for input in case["rows"].as_array().unwrap() {
            let mut row = sample();
            row.mutation_id.0 = input["id"].as_str().unwrap().into();
            row.document_id.0 = input["document"].as_str().unwrap().into();
            row.actor.0 = input["actor"].as_str().unwrap().into();
            row.transaction = Some(TransactionRef { id: input["transaction"].as_str().unwrap().into(), tool: input["tool"].as_str().unwrap().into() });
            row.references = input["references"].as_str().map(str::to_owned);
            match input["schema"].as_str() {
                Some("foreign") => row.diff.schema.0 = "foreign".into(),
                Some("transition") => row.diff.schema.0 = semio_os_spr::causal::transition::HISTORY_TRANSITION_SCHEMA.into(),
                _ => {}
            }
            rows.push(row);
        }
        let schema = sample().diff.schema.0;
        let mut bytes = vec![0x80, 0, b'G', 0, 1, b'e'];
        bytes.extend(semio_os_spr::encode_envelopes(&rows));
        with_verified(&bytes, |source| {
            let (payload, _) = funded(|effect| ReborrowedAtomicPayload::admit(source, effect)).unwrap().unwrap();
            let mut payload = Some(payload);
            let mut origin = Some(AtomicCatalogOrigin { actor_generation: 3, plugin: "plugin".into(), instance: 4, pick: "pick".into(), operation: 5, operation_generation: 6 });
            let (mut owner, _) = funded(|effect| AtomicGroupAccumulator::admit(&mut payload, &mut origin, source, [7;32], "doc", "alice", &schema, effect)).unwrap().unwrap();
            assert!(payload.is_none() && origin.is_none());
            let short = AuthoringWallet::new(GRANT, 1).run_invoked(GRANT, 1, |outer| {
                let mut effect = outer.reborrow(GRANT, 1).unwrap();
                owner.step(source, &[7;32], &mut effect)
            }).unwrap().unwrap().output.unwrap().unwrap();
            assert!(short.copied_bytes <= size_of::<AtomicSealedSourceIdentity>() + size_of::<[u8;32]>());
            assert!(owner.rows().is_none());
            let mut failed = false;
            if case["name"] == "source-changed" {
                assert!(funded(|effect| owner.step(source, &[8;32], effect)).is_err());
                with_verified(&bytes, |other| { assert!(funded(|effect| owner.step(other, &[7;32], effect)).is_err()); });
                failed = true;
            } else if case["complete"] == false {
                funded(|effect| owner.step(source, &[7;32], effect)).unwrap();
                assert!(owner.rows().is_none());
                failed = true;
            } else {
                for _ in 0..200000 {
                    if owner.rows().is_some() { break; }
                    if funded(|effect| owner.step(source, &[7;32], effect)).is_err() { failed = true; break; }
                }
            }
            assert_eq!(!failed && owner.rows().is_some(), case["valid"].as_bool().unwrap(), "{}", case["name"]);
            if !failed {
                let expected: Vec<_> = rows.iter().flat_map(|row| row.references.as_deref().map(|line| semio_os_spr::StoredReference::parse(line).unwrap().into_iter().map(|reference| (row.mutation_id.0.clone(), reference)).collect::<Vec<_>>()).unwrap_or_default()).collect();
                let mut actual = Vec::new();
                let mut cursor = owner.references().unwrap();
                for _ in 0..200000 {
                    if cursor.is_complete() { break; }
                    if let Some((Some(claim), _)) = funded(|effect| cursor.step(effect)).unwrap() {
                        assert_eq!(claim.binding(), [7;32]);
                        let origin = claim.origin().unwrap();
                        assert_eq!((origin.actor_generation, origin.plugin.as_str(), origin.instance, origin.pick.as_str(), origin.operation, origin.operation_generation), (3, "plugin", 4, "pick", 5, 6));
                        assert_eq!(claim.source_identity(), source.sealed_identity());
                        assert_eq!(claim.document(), "doc");
                        assert_eq!(claim.edit_id(), b"e");
                        actual.push((claim.mutation_id().to_owned(), claim.reference()));
                    }
                }
                assert!(cursor.is_complete());
                assert_eq!(actual, expected);
            }
            for _ in 0..200000 {
                if owner.terminal_is_empty() { break; }
                drive(GRANT, 1 << 20, |effect| owner.close(4096, effect)).result.unwrap();
            }
            assert!(owner.terminal_is_empty());
        });
    }
}
