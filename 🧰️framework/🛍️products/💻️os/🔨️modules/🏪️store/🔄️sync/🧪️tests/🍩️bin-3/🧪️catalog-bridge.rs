use semio_framework_value_testing_allocator as _;
use semio_framework_value_clone_source_testing::drive::drive;
use semio_framework_blob_folder::OwnedBlobSource;
use semio_framework_value::{AuthoringWallet, RetainedAllocationEffect, RetainedCloneGrant};
use semio_os_spr::{CausalPayload, StoredReference, TransactionRef, atomic_group::{AtomicBackbonePart, AtomicBackboneSections, AtomicBackboneSender, VerifiedAtomicBackbone, reborrowed_payload::ReborrowedAtomicPayload}};
use semio_os_store_backbone::atomic_transport::{document_binding, AtomicPortScope, atomic_accumulator::{AtomicCatalogOrigin, AtomicGroupAccumulator}};
use semio_os_store_sync::CatalogSourceScope;
use semio_os_store_sync_native::catalog_root::{CatalogSourceCustody, CatalogRosterStep, ScopedCatalogRoster};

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
    let frame = frame.unwrap(); assert!(sender.terminal_is_empty());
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

#[test]
fn sealed_operation_claim_reaches_only_its_scoped_private_root() {
    let parent = std::env::temp_dir().join(format!("semio-claim-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let source = OwnedBlobSource::create(&parent).unwrap();
    let file = semio_framework_replication_mutation::ByteReference { root: source.write(b"x").unwrap(), byte_size: 1 };
    let scope = CatalogSourceScope { document: "doc".into(), generation: 3, plugin: "plugin".into(), instance: 4, pick: "pick".into(), operation: 5, operation_generation: 6 };
    let mut custody = CatalogSourceCustody::new(scope.document.clone(), scope.generation);
    custody.admit(scope.clone(), source, vec![StoredReference::Bytes(file)]).unwrap();
    let hex = include_str!("../../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🛫️native/📬️.hex").trim();
    let encoded: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    let mut row = semio_os_spr::decode_envelopes(&encoded).unwrap().remove(0);
    row.mutation_id.0 = "m1".into(); row.document_id.0 = "doc".into(); row.actor.0 = "alice".into();
    row.transaction = Some(TransactionRef { id: "tx".into(), tool: "app#original-media".into() });
    row.references = StoredReference::line(&[StoredReference::Bytes(file)]);
    let schema = row.diff.schema.0.clone();
    let mut bytes = vec![0x80, 0, b'G', 0, 1, b'e']; bytes.extend(semio_os_spr::encode_envelopes(&[row]));
    let port = AtomicPortScope { document: "doc".into(), actor_generation: 3, plugin: "plugin".into(), app: "app".into(), instance: 4, actor_uri: "uri".into(), document_key: "key".into(), binding_generation: 9 };
    let binding = document_binding(port.binding_generation, port.instance);
    with_verified(&bytes, |source| {
        let (payload, _) = funded(|effect| ReborrowedAtomicPayload::admit(source, effect)).unwrap().unwrap();
        let mut payload = Some(payload);
        let mut origin = Some(AtomicCatalogOrigin { actor_generation: 3, plugin: "plugin".into(), instance: 4, pick: "pick".into(), operation: 5, operation_generation: 6 });
        let (mut owner, _) = funded(|effect| AtomicGroupAccumulator::admit(&mut payload, &mut origin, source, binding, "doc", "alice", &schema, effect)).unwrap().unwrap();
        for _ in 0..200000 { if owner.rows().is_some() { break; } funded(|effect| owner.step(source, &binding, effect)).unwrap(); }
        assert!(owner.rows().is_some());
        {
            let mut cursor = owner.references().unwrap();
            let claim = loop { if let Some((Some(claim), _)) = funded(|effect| cursor.step(effect)).unwrap() { break claim; } assert!(!cursor.is_complete()); };
            let mut wrong_port = port.clone(); wrong_port.binding_generation += 1;
            assert!(funded(|effect| ScopedCatalogRoster::begin(&custody, &scope, &wrong_port, &claim, 3, effect)).is_err());
            assert!(funded(|effect| ScopedCatalogRoster::begin(&custody, &scope, &port, &claim, 99, effect)).is_err());
            let mut wrong_scope = scope.clone(); wrong_scope.operation += 1;
            let (mut wrong, _) = funded(|effect| ScopedCatalogRoster::begin(&custody, &wrong_scope, &port, &claim, 3, effect)).unwrap().unwrap();
            let mut missed = false;
            for _ in 0..10000 { if let Some((CatalogRosterStep::Missing, _)) = funded(|effect| wrong.step(effect)).unwrap() { missed = true; break; } }
            assert!(missed);
            let (mut search, _) = funded(|effect| ScopedCatalogRoster::begin(&custody, &scope, &port, &claim, 3, effect)).unwrap().unwrap();
            let mut found = false;
            for _ in 0..10000 {
                if let Some((CatalogRosterStep::Match(probe), _)) = funded(|effect| search.step(effect)).unwrap() {
                    let present = probe.check_on_worker().unwrap().unwrap();
                    assert_eq!(present.reference(), file);
                    assert_eq!(present.scope(), &scope);
                    assert_eq!(present.claim().view().mutation_id, "m1");
                    assert_eq!(present.claim().view().edit_id, b"e");
                    assert_eq!(present.claim().view().source_generation, source.sealed_identity().generation);
                    assert_eq!(present.claim().view().source_address, source.sealed_identity().source.address);
                    assert_eq!(present.claim().view().binding, binding);
                    let destination = semio_framework_blob_folder::BlobFolder::at(parent.join("destination"));
                    let mut turns = 0;
                    let secured = present.secure_on_worker(&destination, &|| false, &mut |_| turns += 1).unwrap();
                    assert!(secured.matches_destination(&destination));
                    assert_eq!(secured.reference(), file);
                    assert_eq!(secured.claim().view().mutation_id, "m1");
                    assert!(turns > 0);
                    found = true; break;
                }
            }
            assert!(found);
        }
        for _ in 0..200000 { if owner.terminal_is_empty() { break; } drive(GRANT, 1 << 20, |effect| owner.close(4096, effect)).result.unwrap(); }
        assert!(owner.terminal_is_empty());
    });
    drop(custody);
    std::fs::remove_dir_all(parent).unwrap();
}
