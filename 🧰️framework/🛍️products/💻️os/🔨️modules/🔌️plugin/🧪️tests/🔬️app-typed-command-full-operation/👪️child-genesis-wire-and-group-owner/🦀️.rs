    /// 👪️ Child genesis, wire and group owner: the revision change between preparation turns, private child genesis, nested owner retirement and the one retained async group owner.

    use semio_plugin_decl_emission::ChildEmit;
#[test]
    fn document_revision_change_between_ephemeral_preparation_turns_closes_without_publishing_the_lane_root() {
        let mut original_scope = artifact_app_laws::OriginalFixtureScope::admit();
        let canonical_revision = [3; 32];
        let operation = semio_framework_job::Operation::new(semio_framework_job::OperationId(93), semio_framework_job::RevisionId(u64::from_be_bytes([3; 8])), semio_framework_job::Generation(0), 17);
        let mut presence = store::PresenceStore::<PublicationPresence, PublicationPresenceMutation>::new(PublicationPresence::default());
        let root_factory: std::sync::Arc<dyn store::SnapshotRetirementFactory<PublicationPresence>> = std::sync::Arc::new(semio_framework_value::SharedValueRetirementFactory::<PublicationPresence>::default());
        presence.install_local_retirement_factory(root_factory.clone()).unwrap();
        let initial_root = presence.local_read().unwrap();
        let factory = TwoTurnPublicationPresencePreparationFactory;
        let mut publication = presence.begin_publish_one(operation.operation, 0, ChangePublicationPresence { revision: 1 }.into(), Some(&factory), Some(root_factory.clone())).expect("two-turn presence publication admits");
        let grant = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 64, maximum_capacity_bytes: 64, maximum_release_bytes: 64, maximum_depth: 128 };
        assert!(matches!(advance_cancellation_presence(&mut presence, &mut publication, grant, original_scope.cx()), store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Progress(_) | store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::PreparationProgress(_, _)));
        assert!(std::ptr::eq(initial_root.get(), presence.local()));
        assert_eq!(presence.generation_now(), 0);

        let changed_document_revision = [4; 32];
        assert!(!typed_operation_document_is_fresh(&operation, canonical_revision, changed_document_revision, 0));
        publication.begin_close();
        let mut saw_indivisible_release = false;
        let mut saw_indivisible_capacity = false;
        for _ in 0..2048 {
            if publication.terminal_is_empty() { break; }
            let demand = publication.retirement_demands(grant.maximum_copy_bytes).unwrap();
            if demand.release_bytes > grant.maximum_release_bytes || demand.capacity_bytes > grant.maximum_capacity_bytes {
                let ceiling = artifact_app_laws::fixture_mounted_policy().close;
                assert!(demand.release_bytes <= ceiling.maximum_release_bytes && demand.capacity_bytes <= ceiling.maximum_capacity_bytes, "production close policy cannot fund {demand:?}");
                close_cancellation_presence_publication(&mut publication, grant, original_scope.cx());
                assert_eq!(publication.retirement_demands(grant.maximum_copy_bytes).unwrap(), demand, "an underfunded owner turn must retain its frontier");
                assert!(!publication.terminal_is_empty());
                assert!(std::ptr::eq(initial_root.get(), presence.local()));
                assert_eq!(presence.generation_now(), 0);
                saw_indivisible_release |= demand.release_bytes > grant.maximum_release_bytes;
                saw_indivisible_capacity |= demand.capacity_bytes > grant.maximum_capacity_bytes;
            }
            let funded = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_capacity_bytes: grant.maximum_capacity_bytes.max(demand.capacity_bytes), maximum_release_bytes: grant.maximum_release_bytes.max(demand.release_bytes), ..grant };
            assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(funded.retained_grant(), demand), "publication close demand {demand:?} exceeds {funded:?}");
            let cx = original_scope.cx();
            let before = cx.retained_progress();
            let work = cx.original_work_units_spent();
            let fuel = cx.fuel_remaining();
            let receiving = cx.original_receiving_scope_held();
            close_cancellation_presence_publication(&mut publication, funded, cx);
            assert!(cx.retained_progress() != before || cx.original_work_units_spent() > work || cx.fuel_remaining() < fuel, "funded publication close made no progress, demand {demand:?}, receiving {receiving} -> {}, work {work} -> {}, fuel {fuel} -> {}", cx.original_receiving_scope_held(), cx.original_work_units_spent(), cx.fuel_remaining());
        }
        assert!(publication.terminal_is_empty());
        assert!(saw_indivisible_release, "the fixture must exercise the separately quoted owner release");
        assert!(saw_indivisible_capacity, "the fixture must exercise the separately quoted owner capacity");
        assert!(std::ptr::eq(initial_root.get(), presence.local()));
        assert_eq!(presence.generation_now(), 0);
        drop(initial_root);
        let mut close = presence.begin_retirement(std::sync::Arc::new(PublicationPresence::default()), |_| true).ok().unwrap();
        for _ in 0..2048 {
            let quoted = RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:64};
            let complete = original_scope.cx().with_retained_loan(quoted, |same| {
                let issued = same.retained_grant();
                let outcome = same.with_original_effect(issued, |_, effect| { let result = close.close_step(effect); semio_framework_value::RetirementPollExit::settle(effect, result) }).map_err(semio_framework_job::OriginalTurnFailure::from)?;
                let Some((poll, performed)) = outcome else { return Ok(false) };
                same.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
                let semio_framework_value::RetainedWorkPoll::Complete(turn) = poll else { return Ok(false) };
                let step = turn.result.map_err(semio_framework_job::OriginalTurnFailure::from)?;
                assert!(step.progress().fits(quoted), "presence close progress {:?} exceeds {quoted:?}", step.progress());
                Ok(matches!(step, RetainedCloneStep::Complete(_)))
            }).unwrap_or_else(|error| panic!("presence close: {error:?}"));
            if complete {
                break;
            }
        }
        assert!(close.terminal_is_empty());
    }

    #[test]
    fn private_child_genesis_wire_retains_exact_identity_and_indivisible_backing() {
        let fixture: Value = serde_json::from_str(include_str!("../../../🧩️composition/📨️emission/🌱️genesis/🧪️tests/🧫️fixtures/🔣️.json")).expect("neutral private genesis contract");
        let source=&fixture["source"];
        let reference=&source["reference"];
        let genesis=ChildEmitGenesis {
            reference: ArtifactRef { artifact_id:reference["artifactId"].as_str().unwrap().into(), dialect: ArtifactDialect { artifact_kind:reference["dialect"]["artifactKind"].as_str().unwrap().into(), standard:reference["dialect"]["standard"].as_str().unwrap().into(), subset:reference["dialect"]["subset"].as_str().unwrap().into() } },
            initial_pack: serde_json::to_vec(&fixture["initial"]["brep"]).unwrap(),
        };
        let mut child=ChildEmit::open(source["slot"].as_str().unwrap(),source["childId"].as_str().unwrap(),0);
        child.genesis=Some(genesis);
        assert_ne!(child.child_id,child.genesis.as_ref().unwrap().reference.artifact_id);
        let independent=serde_json::to_value(&child).expect("independent exact genesis projection");
        assert_eq!(independent["genesis"]["reference"],source["reference"]);
        assert_eq!(Value::from(semio_framework_value::ToValue::to_value(&child)),independent);
        let wire=ChildEmit::encode_groups(std::slice::from_ref(&child));
        let mut decoded=ChildEmit::decode_groups(&wire).expect("exact genesis wire roundtrip");
        assert_eq!(decoded[0],child);
        let pointer=child.genesis.as_ref().unwrap().initial_pack.as_ptr();
        let bytes=child.retirement_demands().unwrap().release_bytes;
        let depth=child.retirement_demands().unwrap().depth;
        assert!(bytes>0);
        use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
        let yielded=RetainedCloneStep::Progress(RetainedCloneProgress::default());
        for _ in 0..4 {
            assert_eq!(child.close_one(RetainedCloneGrant::one_release_turn(bytes-1,depth)).unwrap(),yielded);
            assert_eq!(child.genesis.as_ref().unwrap().initial_pack.as_ptr(),pointer);
            assert_eq!(child.genesis.as_ref().unwrap().reference.artifact_id,reference["artifactId"].as_str().unwrap());
        }
        assert_eq!(child.close_one(RetainedCloneGrant{maximum_items:0,..RetainedCloneGrant::one_release_turn(bytes,depth)}).unwrap(),yielded);
        assert_eq!(child.close_one(RetainedCloneGrant::one_release_turn(bytes,depth)).unwrap(),RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()}));
        for child in std::iter::once(&mut child).chain(decoded.iter_mut()) {
            for _ in 0..32 {
                let demand=child.retirement_demands().unwrap();
                let grant=RetainedCloneGrant::one_release_turn(demand.release_bytes,demand.depth);
                match child.close_one(grant).unwrap() {
                    RetainedCloneStep::Progress(progress)=>assert!(progress.fits(grant)),
                    RetainedCloneStep::Complete(_)=>break,
                }
            }
            assert!(child.genesis.is_none());
            assert_eq!(child.retirement_demands().unwrap().release_bytes,0);
        }
    }

    #[test]
    fn retained_child_wire_rejection_waits_for_its_indivisible_backing_grant() {
        let fixture: Value = serde_json::from_str(include_str!("../../../../🏪️store/🧪️tests/🧫️fixtures/📢️member-publication.json")).expect("retained child fixture");
        let row = &fixture["orderedMembers"][0];
        let mut wire = row["wire"].as_str().unwrap().as_bytes().to_vec();
        wire.resize(wire.len() + row["paddingBytes"].as_u64().unwrap() as usize, b' ');
        let wire_bytes = wire.len();
        let mut child = ChildEmit {
            genesis: None,
            owner: String::new(),
            slot: "slot".into(),
            child_id: "child".into(),
            ops: vec![wire],
            op_schema: SchemaId("demo.member.json-number".into()),
            labels: vec![LocalizedLabel::native("ä🧩", "ß🎯")],
        };
        use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep};
        let page = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:4096, maximum_capacity_bytes:4096, maximum_release_bytes:4096, maximum_depth:semio_framework_value_ordered::ordered::MAX_AVL_HEIGHT * 5 + 16 };
        assert_eq!(child.close_one(semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 0, ..page }).unwrap(), RetainedCloneStep::Progress(RetainedCloneProgress::default()));
        assert_eq!(child.ops[0].len(), wire_bytes);
        assert!(child.retirement_demands().unwrap().release_bytes > page.maximum_release_bytes);
        assert_eq!(child.close_one(page).unwrap(), RetainedCloneStep::Progress(RetainedCloneProgress::default()));
        assert_eq!(child.ops[0].len(), wire_bytes);
        let mut bytes = 0;
        let mut complete = false;
        for _ in 0..wire_bytes + 128 {
            let demand = child.retirement_demands().unwrap();
            let grant = RetainedCloneGrant { maximum_release_bytes: demand.release_bytes.max(page.maximum_release_bytes), maximum_depth: demand.depth.max(page.maximum_depth), ..page };
            match child.close_one(grant).unwrap() {
                RetainedCloneStep::Progress(progress) => {
                    assert!(progress.fits(grant));
                    bytes += progress.released_bytes;
                }
                RetainedCloneStep::Complete(_) => {
                    complete = true;
                    break;
                }
            }
        }
        assert!(complete);
        assert!(bytes >= wire_bytes);
        assert!(child.ops.is_empty() && child.labels.is_empty() && child.slot.is_empty() && child.child_id.is_empty() && child.op_schema.0.is_empty());
    }

    #[test]
    fn typed_child_publication_has_one_retained_async_group_owner_and_never_clone_publishes() {
        let source = instance_source();
        let child_start = source.rfind("async fn publish_mounted_typed_child_operation_unit(").expect("retained child publisher");
        let child_end = source[child_start..].find("fn publish_mounted_typed_operation_unit(").map(|offset| child_start + offset).expect("retained child publisher end");
        let child_publisher = &source[child_start..child_end];
        for retained_seam in
            ["PendingChildGroupPublicationPhase::Ready", "pending.native_receiver", "pending.native_batch", "pending.native_children.push", "emit.owned_child_emits=std::mem::take(&mut pending.native_children)"]
        {
            assert!(child_publisher.contains(retained_seam), "retained Child publication lost its exact owner seam: {retained_seam}");
        }
        for forbidden in ["child_emits.last().cloned()", "vec![child.clone()]", "for child in pending.child_emits.clone()"] {
            assert!(!child_publisher.contains(forbidden), "retained Child publication restored clone-then-publish: {forbidden}");
        }
        let publisher_start = child_end;
        let publisher_end = source[publisher_start..].find("pub async fn advance_typed_operation_publication_one").map(|offset| publisher_start + offset).expect("typed publisher end");
        let publisher = &source[publisher_start..publisher_end];
        let parent_guard = publisher.find("if emit.child_emits.is_empty() && emit.owned_child_emits.is_empty()").expect("parent publication group guard");
        let retained_install = publisher.find("PendingChildGroupPublication::new(").expect("retained child owner install");
        assert!(parent_guard < retained_install, "parent mutations must remain group-owned whenever Child output is present");
        assert!(source.contains("ArtifactToolPublicationLane::Child => None"));
        let group = module_source("🧵️instance/🧾️typed-operations/📥️staging/🪆️child-group/🦀️.rs");
        let claim = group.find("lease.try_claim_publication()").expect("private group publication claim");
        let freshness = group[claim..].find("mounted.captured_child_content_generation==self.child_composition.child_content_generation").map(|offset| claim + offset).expect("captured child generation");
        let digest = group[freshness..].find("captured.identity_digest()==self.child_composition.child_content_root.identity_digest()").map(|offset| freshness + offset).expect("captured child identity");
        let advance = group[digest..].find("self.advance_private_child_group(").map(|offset| digest + offset).expect("private group advance");
        assert!(claim < freshness && freshness < digest && digest < advance);
    }

    /// 🛟️ LAW: a typed mount keeps every original owner (command, admitted wire, cancellation lease, captured child frontier) in its pending cursor until its last fallible step passed, so no early-return exit can drop a shared original alias unretired.
    #[test]
    fn a_typed_mount_takes_its_original_owners_only_after_every_fallible_step() {
        let source = instance_source();
        let start = source.find("pub async fn start_typed_command_operation(").expect("typed mount");
        let end = source[start..].find("self.tools.tool_operations.insert_admitted(").map(|offset| start + offset).expect("typed mount install");
        let mount = &source[start..end];
        let first_take = ["pending.command.take()", "pending.admission.take()", "pending.lease.take()", "pending.children.take()"].iter().map(|take| mount.find(take).expect("owner take")).min().expect("takes");
        for take in ["pending.command.take()", "pending.admission.take()", "pending.lease.take()", "pending.children.take()"] {
            assert_eq!(mount.matches(take).count(), 1, "{take} is taken exactly once");
        }
        let fallible = ["?;", "?)", "?,", ".await?"];
        let after_takes = &mount[first_take..];
        for line in after_takes.lines() {
            assert!(!fallible.iter().any(|mark| line.contains(mark)), "a fallible step follows the original owner takes: {line}");
        }
        let before_takes = &mount[..first_take];
        assert!(before_takes.contains("capture_typed_command_roots(") && before_takes.contains("stage_original_step(") && before_takes.contains("advance_admission(cx)"), "the fallible captures stay ahead of the takes");
    }
