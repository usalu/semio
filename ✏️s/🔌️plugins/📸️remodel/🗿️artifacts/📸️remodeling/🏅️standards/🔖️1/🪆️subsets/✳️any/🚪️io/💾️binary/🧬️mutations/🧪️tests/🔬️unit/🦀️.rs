use crate::standards::v1::subsets::any::io::binary::mutations::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene;

#[semio_framework_async_macros::async_test]
async fn op_binary_round_trips_and_agrees_with_text() {
    let scene = default_remodeling_scene();
    let operation = semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_feature_params::update_feature_params(scene.params.feature);
    semio_os_store_test_support::assert_op_text_binary_equivalence(&operation);
    let bytes = encode_op(&operation).expect("encode");
    assert_eq!(decode_op(&bytes).expect("decode"), operation);
    protocol::os_dsl::original_receiving::check_receiving_round_trip(std::slice::from_ref(&operation))
        .expect("native cursor receives the authored raw Pack record");
}

/// 📄️ Full `print_document_text`/`parse_document_text` round trip through a live `ArtifactStore`
/// with an applied edit, the ground-truth contract for replacing the JSON envelope with text files.
#[semio_framework_async_macros::async_test]
async fn store_roundtrips_through_document_text() {
    let initial = default_remodeling_scene();
    let envelope = store::os_store::document_materialize::create_document_envelope("test/v1", "test", initial, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("valid artifact store fixture");
    store.install_document_store_owners_exact(store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot, RemodelingMutation>().expect("funded bounded document owners")).map_err(|(error, _)| error).expect("document owners install");
    let mut feature_params = store.snapshot().expect("initial projection").params.feature;
    feature_params.target_count = 12345;
    store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_feature_params::update_feature_params(feature_params)], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply");
    semio_os_store_test_support::assert_document_text_round_trip(&store).await;
    semio_os_store_test_support::assert_document_pack_round_trip(&store).await;
    store.close_owned_unscheduled().expect("remodeling document store closes through its exact bounded owners");
}

/// 📮️ LAW: a bound store is registered with the bare record body a reload decodes, never the canonical text.
#[test]
fn published_bytes_are_the_frame_a_reload_decodes() {
    use semio_os_kernel::os_store::{ArtifactOperationWire, ArtifactPersistedOperation};
    use crate::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
    let wire = <RemodelingMutation as ArtifactPersistedOperation>::install_persisted_receiving(ArtifactOperationWire::canonical());
    let operation: RemodelingMutation = semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_feature_params::update_feature_params(default_remodeling_scene().params.feature);
    assert!(wire.original_pack_value_is_raw(), "the published operation is not the bare record body");
    assert!(wire.original_pack_value(&operation).is_some(), "the published record projection is absent");
    assert_eq!(<RemodelingMutation as protocol::OpBinary>::decode_op(&<RemodelingMutation as protocol::OpBinary>::encode_op(&operation).expect("published frame")).expect("reload"), operation);
}

#[test]
fn create_asset_original_wire_borrows_the_photo_and_matches_existing_op_binary() {
    use crate::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    use semio_framework_dsl_record::native_encoding::FieldProjectionSource;
    use semio_framework_value_testing_allocator as _;
    fn turn<R>(grant: RetainedCloneGrant, operation: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> R) -> R {
        let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 1024 };
        semio_framework_value::AuthoringWallet::new(stock, 1 << 40).run_invoked(grant, 1 << 20, operation).expect("original effect").expect("original work").output
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️asset-wire.json")).unwrap();
    let other: RemodelingMutation = semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_feature_params::update_feature_params(default_remodeling_scene().params.feature);
    assert!(BorrowedCreateAssetWire::new(&other).is_err());
    for row in fixture["cases"].as_array().unwrap() {
        let repeat = row["repeat"].as_u64().unwrap() as usize;
        let raw = serde_json::json!({"mutation":"createAsset", "key":row["key"], "asset":{"mime":row["mime"], "data":row["data"].as_str().unwrap().repeat(repeat), "width":row["width"], "height":row["height"]}});
        let operation: RemodelingMutation = semio_framework_pack_json::from_json_str(&raw.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let source = BorrowedCreateAssetWire::new(&operation).unwrap();
        assert_eq!(source.projection_identity(), &operation as *const RemodelingMutation as usize);
        let expected = <RemodelingMutation as protocol::OpBinary>::encode_op(&operation).unwrap();
        let golden: Vec<u8> = row["wireHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
        if !golden.is_empty() { assert_eq!(expected, golden); }
        let replacement = operation.clone();
        let foreign = BorrowedCreateAssetWire::new(&replacement).unwrap();
        let RemodelingMutation::CreateAsset(asset) = &operation else { panic!("CreateAsset fixture"); };
        let pointers = (asset.key.as_ptr(), asset.asset.mime.as_ptr(), asset.asset.data.as_ptr());
        for width in fixture["widths"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize).filter(|width| repeat < 1000 || *width == 64) {
            for stop in fixture["cancelTurns"].as_array().unwrap().iter().map(|n| Some(n.as_u64().unwrap() as usize)).chain([None]) {
                let mut cursor = pack::record::BorrowedProjectedPackCursor::default();
                let mut actual = Vec::new();
                for index in 0..1_000_000 {
                    if stop == Some(index) || cursor.is_complete() { break; }
                    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: cursor.next_minimum_copy_bytes().max(width), maximum_capacity_bytes: cursor.next_capacity_byte_demand().unwrap(), maximum_release_bytes: 0, maximum_depth: cursor.next_advance_depth_demand().unwrap() };
                    let mut denials = vec![RetainedCloneGrant { maximum_items: 0, ..grant }];
                    if cursor.next_minimum_copy_bytes() > 0 { denials.push(RetainedCloneGrant { maximum_copy_bytes: cursor.next_minimum_copy_bytes() - 1, ..grant }); }
                    if grant.maximum_capacity_bytes > 0 { denials.push(RetainedCloneGrant { maximum_capacity_bytes: grant.maximum_capacity_bytes - 1, ..grant }); }
                    if grant.maximum_depth > 0 { denials.push(RetainedCloneGrant { maximum_depth: grant.maximum_depth - 1, ..grant }); }
                    for denied_grant in denials {
                        let mut denied = [73u8; 64];
                        let (blocked, allocated, released) = turn(denied_grant, |effect| semio_framework_trace_memory_testing::observe_backing(|| cursor.advance(&source, BorrowedCreateAssetWire::RECORD, &mut denied[..width], effect).unwrap()));
                        assert_eq!((allocated, released), (0, 0));
                        assert_eq!(blocked.progress, RetainedCloneProgress::default());
                        assert_eq!(blocked.written_bytes, 0);
                        assert_eq!(denied, [73u8; 64]);
                    }
                    let mut output = [0u8; 64];
                    let (step, allocated, released) = turn(grant, |effect| semio_framework_trace_memory_testing::observe_backing(|| cursor.advance(&source, BorrowedCreateAssetWire::RECORD, &mut output[..width], effect).unwrap()));
                    assert_eq!((allocated, released), (step.progress.retained_capacity_bytes, step.progress.released_bytes));
                    assert!(step.progress.fits(grant));
                    if index == 0 {
                        let mut untouched = [73u8; 64];
                        let denied = turn(grant, |effect| cursor.advance(&foreign, BorrowedCreateAssetWire::RECORD, &mut untouched[..width], effect));
                        assert!(denied.is_err());
                        assert_eq!(untouched, [73u8; 64]);
                    }
                    assert!(step.written_bytes <= width);
                    actual.extend_from_slice(&output[..step.written_bytes]);
                }
                assert!(expected.starts_with(&actual));
                if stop.is_none() { assert!(cursor.is_complete()); assert_eq!(actual, expected); }
                while !cursor.terminal_is_empty() {
                    let demand = cursor.retirement_demands().unwrap();
                    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                    let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
                    let (blocked, allocated, released) = turn(denied, |effect| semio_framework_trace_memory_testing::observe_backing(|| cursor.close(effect).unwrap()));
                    assert_eq!((allocated, released), (0, 0));
                    assert_eq!(blocked.progress, RetainedCloneProgress::default());
                    assert!(!cursor.terminal_is_empty());
                    if demand.release_bytes > 0 {
                        let denied = RetainedCloneGrant { maximum_release_bytes: demand.release_bytes - 1, ..grant };
                        let (blocked, allocated, released) = turn(denied, |effect| semio_framework_trace_memory_testing::observe_backing(|| cursor.close(effect).unwrap()));
                        assert_eq!((allocated, released), (0, 0));
                        assert_eq!(blocked.progress, RetainedCloneProgress::default());
                        assert!(!cursor.terminal_is_empty());
                    }
                    let (step, allocated, released) = turn(grant, |effect| semio_framework_trace_memory_testing::observe_backing(|| cursor.close(effect).unwrap()));
                    assert_eq!((allocated, released), (step.progress.retained_capacity_bytes, step.progress.released_bytes));
                    assert!(step.progress.fits(grant));
                }
                assert_eq!((asset.key.as_ptr(), asset.asset.mime.as_ptr(), asset.asset.data.as_ptr()), pointers);
            }
        }
    }
}


#[test]
fn create_asset_projected_spr_operation_keeps_producer_and_frame_in_one_custody() {
    use crate::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
    use semio_framework_dsl_record::native_encoding::{FieldProjectionSource, FieldProjectionView};
    struct Broken<'a> { source: &'a dyn FieldProjectionSource, fail: std::cell::Cell<bool> }
    impl FieldProjectionSource for Broken<'_> {
        fn projection_identity(&self) -> usize { self.source.projection_identity() }
        fn projection_view(&self, path: &[usize]) -> Result<FieldProjectionView<'_>, semio_framework_value::ValueError> { if self.fail.get() { Err(semio_framework_value::ValueError::invariant("injected source refusal")) } else { self.source.projection_view(path) } }
        fn projection_key(&self, path: &[usize], index: usize) -> Result<&str, semio_framework_value::ValueError> { self.source.projection_key(path, index) }
    }
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    use semio_os_history_codec::BorrowedProjectedOperation;
    use semio_framework_value_testing_allocator as _;
    fn turn<R>(grant: RetainedCloneGrant, operation: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> R) -> R {
        let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 1024 };
        semio_framework_value::AuthoringWallet::new(stock, 1 << 40).run_invoked(grant, 1 << 20, operation).expect("original effect").expect("original work").output
    }
    fn prefix(mut length: usize) -> Vec<u8> {
        let mut result = vec![2];
        loop { let byte = (length & 127) as u8; length >>= 7; result.push(byte | if length == 0 { 0 } else { 128 }); if length == 0 { return result; } }
    }
    fn grant(demand: semio_framework_value::RetirementDemand) -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(64), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) }
    }
    fn close<F: Copy + Eq>(owner: &mut BorrowedProjectedOperation<F>) {
        while !owner.terminal_is_empty() {
            let funded = grant(owner.retirement_demands().unwrap());
            let denied = RetainedCloneGrant { maximum_items: 0, ..funded };
            let (blocked, allocated, released) = turn(denied, |effect| semio_framework_trace_memory_testing::observe_backing(|| owner.close(effect).unwrap()));
            assert_eq!((blocked.progress, allocated, released), (RetainedCloneProgress::default(), 0, 0));
            let (step, allocated, released) = turn(funded, |effect| semio_framework_trace_memory_testing::observe_backing(|| owner.close(effect).unwrap()));
            assert_eq!((allocated, released), (step.progress.retained_capacity_bytes, step.progress.released_bytes));
            assert!(step.progress.fits(funded));
        }
    }
    #[derive(Clone, Copy, PartialEq, Eq)]
    struct FullFrontier { revision: [u8; 32], generation: u64, children: u64, incarnation: u64 }
    fn full(value: &serde_json::Value) -> FullFrontier {
        let hex = value["revision"].as_str().unwrap();
        let mut revision = [0; 32];
        for (index, byte) in revision.iter_mut().enumerate() { *byte = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).unwrap(); }
        FullFrontier { revision, generation: value["generation"].as_u64().unwrap(), children: value["children"].as_u64().unwrap(), incarnation: value["incarnation"].as_u64().unwrap() }
    }
    let frontiers: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪆️children/📥️staging/🧵️instance-root/🧫️archive-frontier.json")).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️asset-wire.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let repeat = row["repeat"].as_u64().unwrap() as usize;
        let raw = serde_json::json!({"mutation":"createAsset", "key":row["key"], "asset":{"mime":row["mime"], "data":row["data"].as_str().unwrap().repeat(repeat), "width":row["width"], "height":row["height"]}});
        let operation: RemodelingMutation = semio_framework_pack_json::from_json_str(&raw.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let source = BorrowedCreateAssetWire::new(&operation).unwrap();
        let binary = <RemodelingMutation as protocol::OpBinary>::encode_op(&operation).unwrap();
        let mut expected = prefix(binary.len()); expected.extend_from_slice(&binary);
        let RemodelingMutation::CreateAsset(asset) = &operation else { panic!("CreateAsset fixture"); };
        let pointers = (asset.key.as_ptr(), asset.asset.mime.as_ptr(), asset.asset.data.as_ptr());
        for width in [1, 7, 64].into_iter().filter(|width| repeat < 1000 || *width == 64) {
            for cut in [Some(0), Some(1), Some(11), Some(101), Some(usize::MAX), None] {
                let mut owner = BorrowedProjectedOperation::new(&source, 73, BorrowedCreateAssetWire::RECORD);
                let mut actual = Vec::new();
                for index in 0..2_000_000 {
                    if cut == Some(index) || (cut == Some(usize::MAX) && !actual.is_empty()) || owner.is_complete() { break; }
                    let funded = grant(owner.advance_demands().unwrap());
                    let reborrowed = BorrowedCreateAssetWire::new(&operation).unwrap();
                    let denied = RetainedCloneGrant { maximum_items: 0, ..funded };
                    let mut unchanged = [73u8; 64];
                    let (blocked, allocated, released) = turn(denied, |effect| semio_framework_trace_memory_testing::observe_backing(|| owner.advance(&reborrowed, 73, &mut unchanged[..width], effect).unwrap()));
                    assert_eq!((blocked.written, blocked.progress, allocated, released), (0, RetainedCloneProgress::default(), 0, 0));
                    assert_eq!(unchanged, [73u8; 64]);
                    let mut output = [0u8; 64];
                    let (step, allocated, released) = turn(funded, |effect| semio_framework_trace_memory_testing::observe_backing(|| owner.advance(&reborrowed, 73, &mut output[..width], effect).unwrap()));
                    assert_eq!((allocated, released), (step.progress.retained_capacity_bytes, step.progress.released_bytes));
                    assert!(step.progress.fits(funded));
                    actual.extend_from_slice(&output[..step.written]);
                }
                assert!(expected.starts_with(&actual));
                if cut.is_none() { assert!(owner.is_complete()); assert_eq!(actual, expected); }
                close(&mut owner);
                assert_eq!((asset.key.as_ptr(), asset.asset.mime.as_ptr(), asset.asset.data.as_ptr()), pointers);
            }
        }
        let mut owner = BorrowedProjectedOperation::new(&source, 73, BorrowedCreateAssetWire::RECORD);
        let funded = grant(owner.advance_demands().unwrap());
        let mut unchanged = [73u8; 64];
        assert!(turn(funded, |effect| owner.advance(&source, 74, &mut unchanged, effect)).is_err());
        assert_eq!(unchanged, [73u8; 64]);
        assert!(turn(funded, |effect| owner.advance(&source, 73, &mut unchanged, effect)).is_err());
        close(&mut owner);
        if repeat < 1000 {
            for row in frontiers.as_array().unwrap() {
                let before = full(&row["before"]); let after = full(&row["after"]);
                let mut owner = BorrowedProjectedOperation::new(&source, before, BorrowedCreateAssetWire::RECORD);
                let funded = grant(owner.advance_demands().unwrap());
                let mut untouched = [73u8; 64];
                let reborrowed = BorrowedCreateAssetWire::new(&operation).unwrap();
                turn(funded, |effect| owner.advance(&reborrowed, before, &mut untouched, effect).unwrap());
                let funded = grant(owner.advance_demands().unwrap());
                let reborrowed = BorrowedCreateAssetWire::new(&operation).unwrap();
                let result = turn(funded, |effect| owner.advance(&reborrowed, after, &mut untouched, effect));
                assert_eq!(result.is_ok(), row["same"].as_bool().unwrap(), "{}", row["name"]);
                assert_eq!(untouched, [73u8; 64]);
                close(&mut owner);
            }
            let replacement = operation.clone();
            let foreign = BorrowedCreateAssetWire::new(&replacement).unwrap();
            let mut owner = BorrowedProjectedOperation::new(&source, 73u64, BorrowedCreateAssetWire::RECORD);
            let funded = grant(owner.advance_demands().unwrap());
            let mut untouched = [73u8; 64];
            assert!(turn(funded, |effect| owner.advance(&foreign, 73, &mut untouched, effect)).is_err());
            assert_eq!(untouched, [73u8; 64]);
            close(&mut owner);
            let broken = Broken { source: &source, fail: std::cell::Cell::new(false) };
            let mut failed_owner = BorrowedProjectedOperation::new(&broken, 73, BorrowedCreateAssetWire::RECORD);
            let funded = grant(failed_owner.advance_demands().unwrap());
            let mut withheld = [73u8; 64];
            turn(funded, |effect| failed_owner.advance(&broken, 73, &mut withheld, effect).unwrap());
            broken.fail.set(true);
            let mut failed = false;
            for _ in 0..10000 {
                let funded = grant(failed_owner.advance_demands().unwrap());
                if turn(funded, |effect| failed_owner.advance(&broken, 73, &mut withheld, effect)).is_err() { failed = true; break; }
                assert_eq!(withheld, [73u8; 64]);
            }
            assert!(failed);
            assert_eq!(withheld, [73u8; 64]);
            close(&mut failed_owner);
            let mut owner = BorrowedProjectedOperation::new(&source, 73, BorrowedCreateAssetWire::RECORD);
            loop {
                let funded = grant(owner.advance_demands().unwrap());
                let step = turn(funded, |effect| owner.advance(&source, 73, &mut unchanged, effect).unwrap());
                if step.written > 0 { break; }
                assert!(!owner.is_complete());
            }
            let funded = grant(owner.advance_demands().unwrap());
            unchanged.fill(73);
            assert!(turn(funded, |effect| owner.advance(&source, 74, &mut unchanged, effect)).is_err());
            assert_eq!(unchanged, [73u8; 64]);
            close(&mut owner);
        }
    }
}
