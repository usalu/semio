//! 🔬️ Borrowed durable wire projections preserve the portable schema and original source fields.
use crate::lifted_durable_group::DurableOwnedGroupAnchorV1;
use semio_framework_dsl_record::{DslField,native_encoding::FieldProjectionView as View};
fn project(source:&impl DslField,path:&mut Vec<usize>)->serde_json::Value{
    match source.projection_view(path).unwrap(){
        View::IntrinsicText(value)=>serde_json::Value::String(value.into()),
        View::IntrinsicObject(count)=>{let mut object=serde_json::Map::new();for index in 0..count{let key=source.projection_key(path,index).unwrap().to_owned();path.push(index);object.insert(key,project(source,path));path.pop();}serde_json::Value::Object(object)},
        _=>panic!("portable anchor has only object and text fields"),
    }
}
#[test]
fn original_durable_wire_projection_matches_portable_anchor(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let input=&fixture["anchor"];let dialect=&input["parent"]["dialect"];let source=DurableOwnedGroupAnchorV1{schema:input["schema"].as_str().unwrap().into(),parent:semio_framework_artifact_reference::ArtifactRef{artifact_id:input["parent"]["artifactId"].as_str().unwrap().into(),dialect:semio_framework_artifact_reference::ArtifactDialect{artifact_kind:dialect["artifactKind"].as_str().unwrap().into(),standard:dialect["standard"].as_str().unwrap().into(),subset:dialect["subset"].as_str().unwrap().into()}},shape:input["shape"].as_str().unwrap().into()};let original=(source.schema.as_ptr(),source.parent.artifact_id.as_ptr());assert_eq!(project(&source,&mut Vec::new()),fixture["anchor"]);assert_eq!(serde_json::to_vec(&project(&source,&mut Vec::new())).unwrap(),serde_json::to_vec(&fixture["anchor"]).unwrap());assert_eq!((source.schema.as_ptr(),source.parent.artifact_id.as_ptr()),original);assert!(source.projection_view(&[3]).is_err());
}

#[test]
fn original_pack_view_matches_the_authored_durable_codec() {
    use crate::lifted_durable_group::{planning::DurablePackOutputV1, DurableUnboundOneItemOutcomeV1, DURABLE_OWNED_GROUP_RECOVERY_PACK_MAX_BYTES};
    use pack::snapshot::{ArtifactDsl, ArtifactPack};
    use semio_framework_dsl_record::BorrowedDslRecord;
    use semio_framework_value::{NativeEncodeControl, RetainedCloneGrant, ValueError};
    use semio_framework_value::native_encoding::{OriginalWorkAuthority, OriginalWorkRecipient, OriginalWorkQuote, OriginalWorkQuoteComplete, OriginalWorkPartialCheck, OriginalWorkPartialCheckComplete, OriginalSourceTurnIdentity};
    struct BoundedWork;
    impl OriginalWorkRecipient for BoundedWork {
        type Context<'turn,'source> = u64 where 'source:'turn;
        fn validate_context<'turn,'source>(&self, _: &u64) -> Result<(), ValueError> where 'source:'turn { Ok(()) }
        fn source_turn<'turn,'source>(&self, _: &u64) -> Option<OriginalSourceTurnIdentity> where 'source:'turn { None }
        fn admits<'reply,'turn,'source>(&mut self, limit: &mut u64, quote: OriginalWorkQuote<'reply>, observed: u64, additional: u64) -> OriginalWorkQuoteComplete<'reply> where 'source:'turn { quote.complete(Ok(observed.checked_add(additional).is_some_and(|total| total <= *limit))) }
        fn settle_partial<'reply,'turn,'source>(&mut self, _: &mut u64, check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source:'turn { check.complete(Ok(())) }
        fn recover_partial<'reply,'turn,'source>(&mut self, _: &mut u64, check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source:'turn { check.complete(Ok(())) }
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for payload in [Vec::new(), vec![0, 1, 127, 255]] {
        let source = DurableUnboundOneItemOutcomeV1 {
            schema: fixture["anchor"]["schema"].as_str().unwrap().into(),
            recovery_schema: "test.snapshot.v1".into(),
            operation: 1,
            base_generation: 2,
            base_revision: [3; 32],
            base_applied_edit_count: 4,
            next_sequence_number: 5,
            next_clock_canonical_json: b"{}".to_vec(),
            actor: "user:test".into(),
            edit_without_group_canonical_json: b"{}".to_vec(),
            post_snapshot_pack: payload,
        };
        let expected = source.encode_pack();
        let mut output = DurablePackOutputV1::default();
        let mut accepted = |_| true;
        let mut native = NativeEncodeControl::new_retained(&mut accepted);
        let mut issuer = OriginalWorkAuthority::new(BoundedWork);
        let mut turns = 0usize;
        while !output.ready() {
            turns += 1;
            assert!(turns < 1_000_000, "snapshot Pack view must make bounded progress");
            let demand = output.next_demand().unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
            let view = semio_os_store_text_io::OriginalSnapshotPackView { source: &source, spec: <DurableUnboundOneItemOutcomeV1 as BorrowedDslRecord>::RECORD, envelope: <DurableUnboundOneItemOutcomeV1 as ArtifactDsl>::envelope_id() };
            let mut work_budget = 4096;
            let progress = issuer.with_loan(&mut work_budget, |loan| native.with_work_recipient(loan, |native| output.advance_view(view, DURABLE_OWNED_GROUP_RECOVERY_PACK_MAX_BYTES, grant, native))).unwrap().unwrap();
            assert!(progress.fits(grant));
        }
        let demand = output.next_take_demand();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: 1, ..Default::default() };
        let (bytes, _) = output.take(grant).unwrap();
        assert_eq!(bytes, expected);
        assert!(output.terminal_is_empty());
    }
}
