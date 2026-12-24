use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
mod laws {
    //! 🧪️ Task 4's seven laws. Every routing/registration law runs against a LOCAL `EntryMap`
    //! (never the process-global `IO_MECHANISM_REGISTRY`) so tests never interfere with each
    //! other under the test harness's default parallel execution — only
    //! `conformance_runs_after_deserialize` exercises the public constructor + `IoEntry.run`
    //! directly (no registry needed for that one at all).
    use super::*;
    use semio_framework_io_schema::CARRIER_TEXT;
    use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const A: Dialect = Dialect { artifact_kind: "test.io-mechanism.a", standard: StandardId("1"), subset: SubsetId("*") };
    const B: Dialect = Dialect { artifact_kind: "test.io-mechanism.b", standard: StandardId("1"), subset: SubsetId("*") };
    const C: Dialect = Dialect { artifact_kind: "test.io-mechanism.c", standard: StandardId("1"), subset: SubsetId("*") };
    const D: Dialect = Dialect { artifact_kind: "test.io-mechanism.d", standard: StandardId("1"), subset: SubsetId("*") };
    const E: Dialect = Dialect { artifact_kind: "test.io-mechanism.e", standard: StandardId("1"), subset: SubsetId("*") };

    // 🚫️async: E4 fn-pointer slot — `IoEntry.run` is a bare `fn` pointer and this test double
    // never suspends, so it needs no `resolve_ready` wrapping either.
    #[allow(clippy::unnecessary_wraps, reason = "IoEntry test doubles must implement its fallible function-pointer contract")]
    fn passthrough(payload: &IoPayload, control: &mut IoRunControl<'_ , '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        Ok(IoOutcome::clean(match payload { IoPayload::Binary(bytes) => IoPayload::Binary(control.encode().map_err(IoError::from_value_error)?.copy_bytes(bytes).map_err(IoError::from_value_error)?), IoPayload::Text(text) => IoPayload::Text(control.encode().map_err(IoError::from_value_error)?.copy_text(text).map_err(IoError::from_value_error)?) }))
    }

    /// 🎟️ Admits every observed decode effect; the run's grants, not a job loan, bound these laws.
    struct AdmittedLoan;
    impl semio_framework_value_testing_admission::OriginalWorkRecipient for AdmittedLoan{
        type Context<'turn,'source>=() where 'source:'turn;
        fn validate_context<'turn,'source>(&self,_:&())->Result<(),semio_framework_value::ValueError>where 'source:'turn{Ok(())}
        fn source_turn<'turn,'source>(&self,_:&())->Option<semio_framework_value_testing_admission::OriginalSourceTurnIdentity>where 'source:'turn{None}
        fn admits<'reply,'turn,'source>(&mut self,_:&mut (),quote:semio_framework_value_testing_admission::OriginalWorkQuote<'reply>,observed:u64,additional:u64)->semio_framework_value_testing_admission::OriginalWorkQuoteComplete<'reply>where 'source:'turn{quote.complete(Ok(observed.checked_add(additional).is_some()))}
        fn settle_partial<'reply,'turn,'source>(&mut self,context:&mut (),check:semio_framework_value_testing_admission::OriginalWorkPartialCheck<'reply>)->semio_framework_value_testing_admission::OriginalWorkPartialCheckComplete<'reply>where 'source:'turn{check.complete(self.validate_context(context))}
        fn recover_partial<'reply,'turn,'source>(&mut self,context:&mut (),check:semio_framework_value_testing_admission::OriginalWorkPartialCheck<'reply>)->semio_framework_value_testing_admission::OriginalWorkPartialCheckComplete<'reply>where 'source:'turn{check.complete(self.validate_context(context))}
    }

    /// 🏭️ Grants every construction quote from the run's own grant and accepts every receipt.
    struct AdmittedConstruction(semio_framework_value::RetainedCloneGrant);
    impl semio_framework_value_testing_admission::OriginalConstructionRecipient for AdmittedConstruction{
        type Context<'turn,'source>=() where 'source:'turn;
        fn validate_context<'turn,'source>(&self,_:&())->Result<(),semio_framework_value::ValueError>where 'source:'turn{Ok(())}
        fn source_turn<'turn,'source>(&self,_:&())->Option<semio_framework_value_testing_admission::OriginalSourceTurnIdentity>where 'source:'turn{None}
        fn submitted<'turn,'source>(&self,_:&())->semio_framework_value::RetainedCloneProgress where 'source:'turn{Default::default()}
        fn grant<'a,'turn,'source>(&mut self,_:&mut (),quote:semio_framework_value_testing_admission::OriginalConstructionGrant<'a>)->semio_framework_value_testing_admission::OriginalConstructionGrantComplete<'a>where 'source:'turn{quote.complete(Ok(self.0))}
        fn accept<'a,'turn,'source>(&mut self,_:&mut (),receipt:semio_framework_value_testing_admission::OriginalConstructionAccept<'a>)->semio_framework_value_testing_admission::OriginalConstructionAcceptComplete<'a>where 'source:'turn{receipt.complete(Ok(()))}
    }

    type Close=semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>;
    fn close_turn(bank:&mut semio_framework_value_testing_admission::EffectBank,grant:semio_framework_value::RetainedCloneGrant,call:impl FnOnce(usize,&mut semio_framework_value::RetainedAllocationEffect<'_>)->Close)->Close {
        let mut call=Some(call);
        let turn=bank.run_outcome(grant,1<<20,|effect|{let body=effect.grant().maximum_copy_bytes;let mut result=None;semio_framework_value_testing_admission::with_original_invocation(None,effect,&mut |effect|result=Some(call.take().expect("close ran once")(body,effect))).unwrap();result.expect("close ran")});bank.take_admitted();turn
    }

    fn with_control<T>(operation:impl FnOnce(&mut IoRunControl<'_, '_>)->T)->T {
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/⏱️control/🔣️.json")).unwrap();
        let maximum=fixture["nativeBytes"].as_u64().unwrap() as usize;
        let grant:semio_framework_value::RetainedCloneGrant=serde_json::from_value(fixture["snapshotGrant"].clone()).unwrap();
        let mut authority=semio_framework_value_testing_admission::OriginalWorkAuthority::new(AdmittedLoan);
        let mut decode_construction=semio_framework_value_testing_admission::OriginalConstructionAuthority::new(AdmittedConstruction(grant));
        let mut encode_construction=semio_framework_value_testing_admission::OriginalConstructionAuthority::new(AdmittedConstruction(grant));
        decode_construction.with_loan(&mut (),|decode_loan|encode_construction.with_loan(&mut (),|encode_loan|authority.with_loan(&mut (),|loan|{let mut loan=loan.reborrow();let mut decode_loan=decode_loan.reborrow();let mut encode_loan=encode_loan.reborrow();
        let mut receive=|_|true;let mut publish=|_|true;
        let mut decode_recipient=semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient::new();
        let mut encode_recipient=semio_framework_value::native_encoding::NativeEncodeRetirementRecipient::new();
        let mut decode=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(maximum,&mut receive);
        let mut encode=semio_framework_value::NativeEncodeControl::new(maximum,&mut publish);
        decode.install_retirement_recipient(&mut decode_recipient).expect("the run owns an explicit decode retirement slot");
        encode.install_retirement_recipient(&mut encode_recipient).expect("the run owns an explicit encode retirement slot");
        decode.install_construction_recipient(&mut decode_loan).expect("the run owns an explicit decode construction loan");
        encode.install_construction_recipient(&mut encode_loan).expect("the run owns an explicit encode construction loan");
        decode.install_work_recipient(&mut loan).expect("the run owns an explicit decode work loan");
        let result={let mut control=IoRunControl::new(&mut decode,&mut encode,grant);operation(&mut control)};
        let mut bank=semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::new(grant,1<<40));
        while decode.has_retirement_owner(){let birth=decode.with_retirement::<_,semio_framework_value::ValueError>(grant,|loan|Ok(if loan.requires_original_birth(){Some(loan.close_original_birth_step(grant))}else{None})).expect("the decode recipient exposes its failure birth");if let Some(birth)=birth{match birth{semio_framework_value::RetainedWorkPoll::Complete(done)=>{done.result.expect("the decode failure birth closes under the run grant");}semio_framework_value::RetainedWorkPoll::Pending{..}=>panic!("decode birth stayed pending")}continue}close_turn(&mut bank,grant,|body,effect|{let mut turn=None;match decode.close_retirement_recipient(body,effect){semio_framework_value::RetainedWorkPoll::Complete(done)=>turn=Some(done),semio_framework_value::RetainedWorkPoll::Pending{..}=>panic!("decode close stayed pending")}turn.unwrap()}).result.expect("the decode recipient closes under the run grant");}
        while encode.has_retirement_owner(){close_turn(&mut bank,grant,|body,effect|{let mut slot=None;{let reply=semio_framework_value_testing_admission::OriginalEffectReply::borrow(&mut slot).unwrap();drop(encode.close_retirement_recipient_into(body,effect,reply).unwrap());}semio_framework_value::RetainedWorkOutcome{result:slot.expect("close recorded its reply"),work:effect.performed_work()}}).result.expect("the encode recipient closes under the run grant");}
        result
        }))).unwrap().unwrap().unwrap()
    }

    async fn key(from: Dialect, into: Dialect) -> EntryKey {
        (ArtifactDialect::from(from), ArtifactDialect::from(into))
    }

    #[semio_framework_async_macros::async_test]
    async fn route_is_deterministic() {
        static AB: IoEntry = IoEntry { owned_serializer: None, from: A, into: B, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: None, run: passthrough };
        static BC: IoEntry = IoEntry { owned_serializer: None, from: B, into: C, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: None, run: passthrough };

        let mut order1: EntryMap = BTreeMap::new();
        order1.insert(key(A, B).await, &AB);
        order1.insert(key(B, C).await, &BC);

        let mut order2: EntryMap = BTreeMap::new();
        order2.insert(key(B, C).await, &BC);
        order2.insert(key(A, B).await, &AB);

        let route1 = resolve_route(&order1, &ArtifactDialect::from(A), &ArtifactDialect::from(C), 3).expect("route exists");
        let route2 = resolve_route(&order2, &ArtifactDialect::from(A), &ArtifactDialect::from(C), 3).expect("route exists");
        assert_eq!(route1.value, route2.value, "route must not depend on registration order");
    }

    #[semio_framework_async_macros::async_test]
    async fn route_respects_max_hops() {
        static AB: IoEntry = IoEntry { owned_serializer: None, from: A, into: B, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: None, run: passthrough };
        static BC: IoEntry = IoEntry { owned_serializer: None, from: B, into: C, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: None, run: passthrough };
        static CD: IoEntry = IoEntry { owned_serializer: None, from: C, into: D, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: None, run: passthrough };
        static DE: IoEntry = IoEntry { owned_serializer: None, from: D, into: E, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: None, run: passthrough };
        let mut registry: EntryMap = BTreeMap::new();
        registry.insert(key(A, B).await, &AB);
        registry.insert(key(B, C).await, &BC);
        registry.insert(key(C, D).await, &CD);
        registry.insert(key(D, E).await, &DE);

        assert!(resolve_route(&registry, &ArtifactDialect::from(A), &ArtifactDialect::from(D), 2).is_err(), "3 hops must fail a max_hops of 2");
        assert!(resolve_route(&registry, &ArtifactDialect::from(A), &ArtifactDialect::from(D), 3).is_ok(), "3 hops must succeed at max_hops 3");
        assert_eq!(resolve_route(&registry, &ArtifactDialect::from(A), &ArtifactDialect::from(E), 10).expect("4 hops are within the limit").value.hops.len(), 4);
    }

    #[semio_framework_async_macros::async_test]
    async fn route_never_cycles() {
        static AB: IoEntry = IoEntry { owned_serializer: None, from: A, into: B, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: None, run: passthrough };
        static BA: IoEntry = IoEntry { owned_serializer: None, from: B, into: A, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: None, run: passthrough };
        static BC: IoEntry = IoEntry { owned_serializer: None, from: B, into: C, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: None, run: passthrough };
        let mut registry: EntryMap = BTreeMap::new();
        registry.insert(key(A, B).await, &AB);
        registry.insert(key(B, A).await, &BA);
        registry.insert(key(B, C).await, &BC);

        let route = resolve_route(&registry, &ArtifactDialect::from(A), &ArtifactDialect::from(C), 3).expect("route exists despite a cycle in the graph");
        assert_eq!(route.value.hops.len(), 2, "the cycle edge B->A must never appear in the winning route");
    }

    #[semio_framework_async_macros::async_test]
    async fn route_prefers_higher_minimum_fidelity() {
        static DIRECT: IoEntry = IoEntry { owned_serializer: None, from: A, into: C, fidelity: IoFidelity::Lossy, direction: IoEntryDirection::Export, sniff: None, run: passthrough };
        static AB: IoEntry = IoEntry { owned_serializer: None, from: A, into: B, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: None, run: passthrough };
        static BC: IoEntry = IoEntry { owned_serializer: None, from: B, into: C, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: None, run: passthrough };
        let mut registry: EntryMap = BTreeMap::new();
        registry.insert(key(A, C).await, &DIRECT);
        registry.insert(key(A, B).await, &AB);
        registry.insert(key(B, C).await, &BC);

        let route = resolve_route(&registry, &ArtifactDialect::from(A), &ArtifactDialect::from(C), 3).expect("route exists").value;
        assert_eq!(route.fidelity, IoFidelity::Exact, "the 2-hop all-Exact route must beat the shorter 1-hop Lossy direct route");
        assert_eq!(route.hops.len(), 2);
    }

    #[semio_framework_async_macros::async_test]
    async fn identify_only_sniffs_carriers() {
        fn always_high(_: &IoPayload) -> Confidence {
            Confidence::High
        }
        static CARRIER_ENTRY: IoEntry = IoEntry { owned_serializer: None, from: CARRIER_TEXT, into: A, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: Some(always_high), run: passthrough };
        static NON_CARRIER_ENTRY: IoEntry = IoEntry { owned_serializer: None, from: B, into: C, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: Some(always_high), run: passthrough };
        let mut registry: EntryMap = BTreeMap::new();
        registry.insert(key(CARRIER_TEXT, A).await, &CARRIER_ENTRY);
        registry.insert(key(B, C).await, &NON_CARRIER_ENTRY);

        let found = resolve_identify(&registry, &IoPayload::Text("hello".to_string())).await;
        assert_eq!(found, vec![(ArtifactDialect::from(A), Confidence::High)], "only the carrier-origin entry may be sniffed");
    }

    /// 🪪️ LAW: raw bytes that are UTF-8 are identified by the text carrier's entries too; other bytes by the binary carrier's only.
    #[semio_framework_async_macros::async_test]
    async fn identify_sniffs_utf8_bytes_as_text() {
        fn text_high(payload: &IoPayload) -> Confidence {
            if matches!(payload, IoPayload::Text(text) if text.starts_with("<svg")) { Confidence::High } else { Confidence::None }
        }
        static TEXT: IoEntry = IoEntry { owned_serializer: None, from: CARRIER_TEXT, into: A, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Import, sniff: Some(text_high), run: passthrough };
        let mut registry: EntryMap = BTreeMap::new();
        registry.insert(key(CARRIER_TEXT, A).await, &TEXT);

        assert_eq!(resolve_identify(&registry, &IoPayload::Binary(b"<svg/>".to_vec())).await, vec![(ArtifactDialect::from(A), Confidence::High)]);
        assert!(resolve_identify(&registry, &IoPayload::Binary(vec![0xff, 0xfe, 0x00])).await.is_empty());
    }

    /// 📨️ LAW: opening an imported composed payload keeps every member, owned by the new document; a plain pack opens alone.
    #[semio_framework_async_macros::async_test]
    async fn an_imported_carrier_opens_with_its_members_owned_by_the_new_document() {
        let dialect = ArtifactDialect::from(A);
        let parent = semio_framework_artifact_reference::ArtifactRef { artifact_id: "import-parent".into(), dialect: dialect.clone() };
        let child = semio_framework_artifact_reference::ArtifactRef { artifact_id: "child".into(), dialect: ArtifactDialect::from(B) };
        let owner = semio_os_store_envelope::owner::OwnerRef { parent: parent.clone(), slot: "slot".into(), child_id: "child".into() };
        let envelope_pack = semio_os_store_text_io::text_format::genesis_member_envelope_pack("test.child", &child, &owner, &[7]).await.expect("member envelope");
        let archived = |reference: &semio_framework_artifact_reference::ArtifactRef| semio_os_channel::DocumentArchiveArtifactRef { artifact_id: reference.artifact_id.clone(), artifact_kind: reference.dialect.artifact_kind.clone(), standard: reference.dialect.standard.clone(), subset: reference.dialect.subset.clone() };
        let member = semio_os_channel::OwnedDocumentMemberPackEntry { ordinal: 0, reference: archived(&child), owner: semio_os_channel::DocumentArchiveOwnerRef { parent: archived(&parent), slot: "slot".into(), child_id: "child".into() }, envelope_pack: envelope_pack.clone() };
        let carrier = semio_os_channel::encode_document_archive_bytes(&semio_os_channel::DocumentArchivePack { parent_pack: vec![1, 2], parent_spr: Vec::new(), members: vec![member] }).expect("carrier");

        let opened = open_imported_document(carrier, "document-1", vec![3]).await.expect("opens");
        assert_eq!((opened.parent_pack.as_slice(), opened.parent_spr.as_slice(), opened.members.len()), ([1, 2].as_slice(), [3].as_slice(), 1));
        assert_eq!(opened.members[0].owner.parent.artifact_id, "document-1");
        assert_ne!(opened.members[0].envelope_pack, envelope_pack, "the member history names the new owner");
        let plain = open_imported_document(vec![9, 9], "document-1", vec![3]).await.expect("opens");
        assert_eq!((plain.parent_pack, plain.members.len()), (vec![9, 9], 0));
    }

    #[semio_framework_async_macros::async_test]
    async fn duplicate_entry_is_a_typed_error() {
        static ENTRY_A: IoEntry = IoEntry { owned_serializer: None, from: A, into: B, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: None, run: passthrough };
        static ENTRY_B: IoEntry = IoEntry { owned_serializer: None, from: A, into: B, fidelity: IoFidelity::Lossy, direction: IoEntryDirection::Export, sniff: None, run: passthrough };

        let mut existing: EntryMap = BTreeMap::new();
        existing.insert(key(A, B).await, &ENTRY_A);

        let same = build_proposed(&[&ENTRY_A]).unwrap();
        assert!(validate_against(&existing, &same).is_ok(), "re-registering the identical entry is idempotent");

        let different = build_proposed(&[&ENTRY_B]).unwrap();
        assert!(matches!(validate_against(&existing, &different), Err(IoRegistryError::Duplicate { .. })), "a different entry for the same (from, into) key is a typed conflict");
    }

    #[semio_framework_async_macros::async_test]
    async fn registration_is_all_or_nothing() {
        static ORIGINAL: IoEntry = IoEntry { owned_serializer: None, from: A, into: B, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: None, run: passthrough };
        static CONFLICTING: IoEntry = IoEntry { owned_serializer: None, from: A, into: B, fidelity: IoFidelity::Lossy, direction: IoEntryDirection::Export, sniff: None, run: passthrough };
        static FRESH: IoEntry = IoEntry { owned_serializer: None, from: D, into: E, fidelity: IoFidelity::Exact, direction: IoEntryDirection::Export, sniff: None, run: passthrough };

        let mut existing: EntryMap = BTreeMap::new();
        existing.insert(key(A, B).await, &ORIGINAL);

        let proposed = build_proposed(&[&CONFLICTING, &FRESH]).expect("the batch is internally conflict-free");
        assert!(matches!(validate_against(&existing, &proposed), Err(IoRegistryError::Duplicate { .. })), "one conflicting key must fail the whole batch");
        assert!(!existing.contains_key(&key(D, E).await), "FRESH must not leak into the registry as a side effect of a failed validation");
        assert_eq!(existing.len(), 1, "existing registry state must be untouched by a failed validation");
    }

    // 🌉️ `serde_json::Value` retired in favor of `dsl::DslValue` — `impl pack::snapshot::ArtifactPack for
    // DslValue` (`🏪️store/🦀️.rs`) already gives it the same "schema-agnostic fixture type" role
    // `serde_json::Value`'s own `impl ArtifactPack` used to play, with no serde dependency.
    struct JsonDeserializer;
    impl Deserializer<semio_framework_value::DslValue> for JsonDeserializer {
        const FROM: Dialect = B;
        const FIDELITY: IoFidelity = IoFidelity::Exact;
        const CONFORMANCE: Option<fn(&semio_framework_value::DslValue) -> Vec<Diagnostic>> = Some(flag_non_object);

        async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<semio_framework_value::DslValue> {
            let IoPayload::Text(text) = payload else {
                return Err(IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,"expected text payload")));
            };
            let value: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str_controlled(text, semio_framework_pack_json::JsonMemberPolicy::Reject, control.decode().map_err(IoError::from_value_error)?).map_err(IoError::from_value_error)?;
            Ok(IoOutcome::clean(value))
        }
    }

    // 🚫️async: E4 fn-pointer slot — assigned directly into `Deserializer::CONFORMANCE`, a plain
    // `Option<fn(&S) -> Vec<Diagnostic>>` const (see that trait's own doc comment for why it
    // cannot be a closure or an `async fn` item).
    fn flag_non_object(value: &semio_framework_value::DslValue) -> Vec<Diagnostic> {
        if matches!(value, semio_framework_value::DslValue::Object(_)) { Vec::new() } else { vec![Diagnostic::error("test.io-mechanism.not-object", semio_framework_diagnostic::TextSpan::at(0, 0), "value is not a JSON object")] }
    }

    /// 🔁️ Echoes the parent value beside every owned child it received (`slot/childId`, archive order).
    struct ChildrenEcho;
    impl Serializer<semio_framework_value::DslValue> for ChildrenEcho {
        const INTO: Dialect = C;
        const FIDELITY: IoFidelity = IoFidelity::Exact;

        async fn serialize(from: &semio_framework_value::DslValue, children: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
            let slots: Vec<String> = children.slots().into_iter().map(|(slot, child_id)| format!("{slot}/{child_id}")).collect();
            Ok(IoOutcome::clean(IoPayload::Text(format!("{from:?}|{}", slots.join(",")))))
        }
    }

    /// 🗃️ A carrier of `parent` owning one child at `content`/`child-1`, with `parent_spr` as its parent history.
    fn composed_carrier(parent: &semio_framework_value::DslValue, parent_spr: Vec<u8>) -> Vec<u8> {
        let artifact = |id: &str, dialect: Dialect| semio_os_channel::DocumentArchiveArtifactRef { artifact_id: id.into(), artifact_kind: dialect.artifact_kind.into(), standard: dialect.standard.0.into(), subset: dialect.subset.0.into() };
        let owner = semio_os_channel::DocumentArchiveOwnerRef { parent: artifact("parent", A), slot: "content".into(), child_id: "child-1".into() };
        let member = semio_os_channel::OwnedDocumentMemberPackEntry { ordinal: 0, reference: artifact("child-1", B), owner, envelope_pack: vec![7] };
        semio_os_channel::encode_document_archive_bytes(&semio_os_channel::DocumentArchivePack { parent_pack: pack::snapshot::ArtifactPack::encode_pack(parent), parent_spr, members: vec![member] }).expect("the carrier encodes")
    }

    /// 🪆️ LAW (design §20.15, readers compose on read): a serializer entry run over a composed head carrier receives the parent and
    /// its owned children; a plain pack reaches it with the empty view; a carrier with parent history or malformed bytes is refused.
    #[semio_framework_async_macros::async_test]
    async fn a_composed_head_carrier_hands_its_owned_children_to_the_serializer() {
        let entry = serializer_entry::<semio_framework_value::DslValue, ChildrenEcho>(A);
        let parent = semio_framework_value::DslValue::String("parent".into());
        let text = |outcome: IoResult<IoPayload>| match outcome.expect("the entry runs").value {
            IoPayload::Text(text) => text,
            IoPayload::Binary(_) => panic!("the echo serializes text"),
        };
        assert_eq!(text(with_control(|control|(entry.run)(&IoPayload::Binary(composed_carrier(&parent, Vec::new())),control))), format!("{parent:?}|content/child-1"));
        assert_eq!(text(with_control(|control|(entry.run)(&IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&parent)),control))), format!("{parent:?}|"));
        assert!(with_control(|control|(entry.run)(&IoPayload::Binary(composed_carrier(&parent, vec![1])),control)).is_err(), "a carrier with parent history is not a head carrier");
        assert!(with_control(|control|(entry.run)(&IoPayload::Binary(vec![semio_os_channel::DOCUMENT_ARCHIVE_VERSION, 0xff]),control)).is_err(), "a malformed carrier is refused");
    }

    /// 🧩️ A parent declaring one `content` child per listed id.
    struct Composite(Vec<String>);
    impl Composite {
        fn value(&self) -> semio_framework_value::DslValue {
            semio_framework_value::DslValue::Array(self.0.iter().cloned().map(semio_framework_value::DslValue::String).collect())
        }
        fn of(value: semio_framework_value::DslValue) -> Self {
            Self(value.as_array().expect("composite ids").iter().map(|id| id.as_str().expect("composite id").to_string()).collect())
        }
    }
    impl pack::snapshot::ArtifactPack for Composite {
        fn encode_pack_with(&self, options: &pack::record::EncodeOptions) -> Result<Vec<u8>, pack::PackError> {
            pack::snapshot::ArtifactPack::encode_pack_with(&self.value(), options)
        }
        fn decode_pack_with(bytes: &[u8], options: &pack::record::DecodeOptions) -> Result<Self, pack::PackError> {
            <semio_framework_value::DslValue as pack::snapshot::ArtifactPack>::decode_pack_with(bytes, options).map(Self::of)
        }
        fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &pack::record::DecodeOptions) -> Result<Self, pack::PackError> {
            <semio_framework_value::DslValue as pack::snapshot::ArtifactPack>::decode_pack_from_source(source, options).map(Self::of)
        }
    }
    impl pack::snapshot::ArtifactNativeSnapshot for Composite {
        fn decode_native_snapshot(payload: pack::snapshot::NativeSnapshotInput<'_>, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, ValueError> {
            <semio_framework_value::DslValue as pack::snapshot::ArtifactNativeSnapshot>::decode_native_snapshot(payload, control).map(Self::of)
        }
        fn encode_native_snapshot(&self, encoding: pack::snapshot::NativeSnapshotEncoding, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<IoPayload, ValueError> {
            pack::snapshot::ArtifactNativeSnapshot::encode_native_snapshot(&self.value(), encoding, control)
        }
    }
    impl semio_framework_schema_composition::ArtifactCompositionFields for Composite {
        fn visit_child_refs<'a, V: semio_framework_schema_composition::ChildRefVisitor<'a>>(&'a self, visitor: &mut V) -> Result<(), V::Error> {
            for id in &self.0 {
                visitor.step()?;
                visitor.child("content", semio_framework_schema_composition::ChildRefFields { child_id: id, artifact_id: id, artifact_kind: B.artifact_kind, standard: B.standard.0, subset: B.subset.0 })?;
            }
            Ok(())
        }
    }

    /// 🧵️ `declared;supplied` comma lists: the parent declares the first ids and members are supplied for the second.
    struct CompositeDeserializer;
    impl ComposedDeserializer<Composite> for CompositeDeserializer {
        const FROM: Dialect = C;
        const INTO: Dialect = A;
        const FIDELITY: IoFidelity = IoFidelity::Exact;

        async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<ComposedSnapshot<Composite>> {
            let IoPayload::Text(text) = payload else { panic!("text fixture") };
            let (declared, supplied) = text.split_once(';').expect("two lists");
            let list = |text: &str| text.split(',').filter(|id| !id.is_empty()).map(str::to_string).collect::<Vec<_>>();
            let mut members = Vec::new();
            for id in list(supplied) {
                let reference = semio_framework_artifact_reference::ArtifactRef { artifact_id: id.clone(), dialect: ArtifactDialect::from(B) };
                members.push(ComposedMember::encode("content", &id, &reference, "test.member", &semio_framework_value::DslValue::String(format!("content of {id}")), control)?);
            }
            Ok(IoOutcome::clean(ComposedSnapshot { parent_id: "parent".into(), parent: Composite(list(declared)), members }))
        }
    }

    /// 🔁️ Echoes every owned child a serializer receives with the content of its envelope.
    struct CompositeEcho;
    impl Serializer<Composite> for CompositeEcho {
        const INTO: Dialect = C;
        const FIDELITY: IoFidelity = IoFidelity::Exact;

        async fn serialize(_: &Composite, children: &ArchiveChildren, _: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
            let mut rows = Vec::new();
            for (slot, child_id) in children.slots() {
                let envelope = children.envelope(slot, child_id).expect("listed member");
                let (pack, _) = semio_framework_async::poll::resolve_ready(semio_os_store_text_io::decode_document_pack_bytes(envelope)).expect("member envelope");
                let content = <semio_framework_value::DslValue as pack::snapshot::ArtifactPack>::decode_pack(&pack).expect("member pack");
                rows.push(format!("{slot}/{child_id}={}", content.as_str().expect("member text")));
            }
            Ok(IoOutcome::clean(IoPayload::Text(rows.join(","))))
        }
    }

    /// 🗃️ LAW: a composed deserializer emits a head carrier its own serializer entry reads with equal members, the plain pack when the
    /// parent owns nothing, and a typed refusal for a duplicate, missing or undeclared member.
    #[semio_framework_async_macros::async_test]
    async fn a_composed_deserializer_emits_the_carrier_its_serializer_reads() {
        let importing = deserializer_entry_composed::<Composite, CompositeDeserializer>();
        let exporting = serializer_entry::<Composite, CompositeEcho>(A);
        assert_eq!((importing.direction, ArtifactDialect::from(importing.from), ArtifactDialect::from(importing.into)), (IoEntryDirection::Import, ArtifactDialect::from(C), ArtifactDialect::from(A)));
        let import = |text: &str| with_control(|control| (importing.run)(&IoPayload::Text(text.into()), control));
        let owned = |text: &str| with_control(|control| {
            (importing.run)(&IoPayload::Text(text.into()), control).expect("measured import");
            control.encode().expect("the run lends its encode control").owned_bytes()
        });
        let member_bytes = serde_json::from_str::<serde_json::Value>(include_str!("../🧫️fixtures/⏱️control/🔣️.json")).unwrap()["composedMemberBytes"].as_u64().unwrap() as usize;
        assert!(owned("one,two;one,two") - owned("one;one") <= member_bytes, "one more member stays within its share of the run");
        let IoPayload::Binary(carrier) = import("one,two;one,two").expect("composed import").value else { panic!("binary carrier") };
        assert_eq!(carrier.first(), Some(&semio_os_channel::DOCUMENT_ARCHIVE_VERSION));
        let echoed = with_control(|control| (exporting.run)(&IoPayload::Binary(carrier), control)).expect("the carrier is accepted").value;
        assert_eq!(echoed, IoPayload::Text("content/one=content of one,content/two=content of two".into()));
        let IoPayload::Binary(plain) = import(";").expect("childless import").value else { panic!("binary pack") };
        assert_eq!(plain, pack::snapshot::ArtifactPack::encode_pack(&Composite(Vec::new())));
        for refused in ["one;one,one", "one,two;one", "one;one,two", "one;two"] {
            assert!(import(refused).is_err(), "{refused} is refused");
        }
    }

    /// 🧲️ LAW: the constructors declare the native side — a serializer entry exports out of its own dialect, a deserializer entry
    /// imports into it.
    #[semio_framework_async_macros::async_test]
    async fn entry_constructors_declare_their_native_side() {
        let exporting = serializer_entry::<semio_framework_value::DslValue, ChildrenEcho>(A);
        assert_eq!((exporting.direction, ArtifactDialect::from(exporting.from), ArtifactDialect::from(exporting.into)), (IoEntryDirection::Export, ArtifactDialect::from(A), ArtifactDialect::from(C)));
        let importing = deserializer_entry::<semio_framework_value::DslValue, JsonDeserializer>(A);
        assert_eq!((importing.direction, ArtifactDialect::from(importing.from), ArtifactDialect::from(importing.into)), (IoEntryDirection::Import, ArtifactDialect::from(B), ArtifactDialect::from(A)));
    }

    #[semio_framework_async_macros::async_test]
    async fn conformance_runs_after_deserialize() {
        let entry = deserializer_entry::<semio_framework_value::DslValue, JsonDeserializer>(A);

        let conforming = with_control(|control|(entry.run)(&IoPayload::Text("{}".to_string()),control)).expect("an empty object deserializes cleanly");
        assert!(conforming.diagnostics.is_empty(), "an object payload has no conformance diagnostics");

        let non_conforming = with_control(|control|(entry.run)(&IoPayload::Text("42".to_string()),control)).expect("deserialize still succeeds when conformance is unhappy");
        assert_eq!(non_conforming.diagnostics.len(), 1, "CONFORMANCE's diagnostics must reach the caller after a successful deserialize");
    }

    #[test]
    fn owned_serializer_factory_identity_is_part_of_registration(){
        use semio_framework_value::retained_clone::{RetainedCloneBirthDemand,RetainedCloneGrant};
        fn demand_a(_: &OwnedSerializerRequest)->Result<RetainedCloneBirthDemand,ValueError>{Ok(RetainedCloneBirthDemand{capacity_bytes:128,depth:1})}
        fn demand_b(_: &OwnedSerializerRequest)->Result<RetainedCloneBirthDemand,ValueError>{Ok(RetainedCloneBirthDemand{capacity_bytes:129,depth:1})}
        fn admit_a(request:OwnedSerializerRequest,_:RetainedCloneGrant)->Result<OwnedSerializerAdmission,OwnedSerializerRefusal>{Err(OwnedSerializerRefusal{error:ValueError::literal(ValueRefusalKind::UnsupportedOwner,"identity A preserves original request"),request,progress:Default::default()})}
        fn admit_b(request:OwnedSerializerRequest,_:RetainedCloneGrant)->Result<OwnedSerializerAdmission,OwnedSerializerRefusal>{Err(OwnedSerializerRefusal{error:ValueError::literal(ValueRefusalKind::UnsupportedOwner,"identity B preserves original request"),request,progress:Default::default()})}
        static ORIGINAL:IoEntry=IoEntry{from:A,into:B,fidelity:IoFidelity::Exact,direction:IoEntryDirection::Export,sniff:None,run:passthrough,owned_serializer:Some(OwnedSerializerFactory{demand:demand_a,admit:admit_a})};
        static IDENTICAL:IoEntry=IoEntry{from:A,into:B,fidelity:IoFidelity::Exact,direction:IoEntryDirection::Export,sniff:None,run:passthrough,owned_serializer:Some(OwnedSerializerFactory{demand:demand_a,admit:admit_a})};
        static DIFFERENT_DEMAND:IoEntry=IoEntry{from:A,into:B,fidelity:IoFidelity::Exact,direction:IoEntryDirection::Export,sniff:None,run:passthrough,owned_serializer:Some(OwnedSerializerFactory{demand:demand_b,admit:admit_a})};
        static DIFFERENT_ADMISSION:IoEntry=IoEntry{from:A,into:B,fidelity:IoFidelity::Exact,direction:IoEntryDirection::Export,sniff:None,run:passthrough,owned_serializer:Some(OwnedSerializerFactory{demand:demand_a,admit:admit_b})};
        static MISSING:IoEntry=IoEntry{from:A,into:B,fidelity:IoFidelity::Exact,direction:IoEntryDirection::Export,sniff:None,run:passthrough,owned_serializer:None};
        let expected:serde_json::Value=serde_json::from_str(include_str!("../../📤️serialization/📦️owned/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();assert_eq!(expected["cases"].as_array().unwrap().len(),21);
        assert!(same_io_entry(&ORIGINAL,&IDENTICAL));assert_eq!(build_proposed(&[&ORIGINAL,&IDENTICAL]).unwrap().len(),1);
        for changed in [&DIFFERENT_DEMAND,&DIFFERENT_ADMISSION,&MISSING]{assert!(!same_io_entry(&ORIGINAL,changed));assert!(matches!(build_proposed(&[&ORIGINAL,changed]),Err(IoRegistryError::Duplicate{..})));}
    }
}