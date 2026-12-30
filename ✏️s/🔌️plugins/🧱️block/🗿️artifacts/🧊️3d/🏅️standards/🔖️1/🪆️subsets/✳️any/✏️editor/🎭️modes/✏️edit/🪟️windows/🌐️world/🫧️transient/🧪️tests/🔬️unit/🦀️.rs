use crate::edit::windows::world::transient::*;
use protocol::{ColdMutation, Mutation, MutationDiff, OpBinary, OpText};
use std::collections::BTreeMap;
use std::mem::size_of;
use store::{snapshot::ArtifactDsl, snapshot::ArtifactPack};

#[test]
fn preview_replacement_publication_and_retirement_obey_tiny_grants() {
    use semio_plugin::WindowTransientOwner;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔀️codec/🔣️.json")).unwrap();
    let owners = Block3dWorldWindowTransientOwner::build_owners();
    for row in fixture["cases"].as_array().unwrap() {
        let before: Block3dWorldWindowTransient = serde_json::from_value(row["before"].clone()).unwrap();
        let after: Block3dWorldWindowTransient = serde_json::from_value(row["after"].clone()).unwrap();
        let mut store = store::TransientStore::<_, Block3dWorldWindowTransientMutation>::new(before);
        let mut allow = |_| true;
        let mut receiving = semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(65536, &mut allow);
        let mut publication = store.begin_publish_one_leased(semio_framework_job::OperationId(1), 0, SetBrushPreview { preview: after.brush_preview }.into(), owners.preparation.as_ref(), owners.state_retirement.clone()).unwrap();
        let zero = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 0, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 8 };
        assert!(matches!(store.advance_publish_one(&mut publication, zero, &mut receiving).unwrap(), store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Blocked));
        assert_eq!(publication.progress().completed_items, 0);
        let commit = publication.commit_demand();
        let prepared_bytes = size_of::<Block3dWorldWindowTransient>() + size_of::<Block3dWorldWindowTransientMutation>();
        let copy_floor = prepared_bytes.max(commit.copy_bytes);
        let capacity_floor = semio_framework_value::shared_retirement_allocation_bytes::<Block3dWorldWindowTransient>().max(commit.capacity_bytes);
        let host = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;
        assert!(host.maximum_copy_bytes >= copy_floor && host.maximum_capacity_bytes >= capacity_floor, "a hover preview must fit one host turn");
        let budget = |copy, capacity| store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: capacity, maximum_release_bytes: 4096, maximum_depth: commit.depth + 1 };
        for short in [budget(copy_floor - 1, capacity_floor), budget(copy_floor, capacity_floor - 1)] {
            let mut last = None;
            for _ in 0..8 {
                last = Some(store.advance_publish_one(&mut publication, short, &mut receiving).unwrap());
            }
            assert!(matches!(last, Some(store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Blocked)), "{last:?}");
            assert_eq!(serde_json::to_value(store.current_root().as_ref()).unwrap(), row["before"]);
        }
        for _ in 0..8 {
            if matches!(store.advance_publish_one(&mut publication, budget(copy_floor, capacity_floor), &mut receiving).unwrap(), store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_, _)) { break; }
        }
        assert_eq!(serde_json::to_value(store.current_root().as_ref()).unwrap(), row["after"]);
        assert_eq!(publication.progress().completed_bytes, prepared_bytes as u64);
        assert!(publication.acknowledge());
        semio_framework_value_clone_source_testing::drive::warm();
        let idle = semio_framework_value_clone_source_testing::drive::drive(zero.retained_grant(), 1 << 20, |effect| publication.close_step(zero.maximum_copy_bytes, effect));
        assert!(matches!(idle.result.unwrap(), semio_framework_value::retained_clone::RetainedCloneStep::Progress(progress) if progress == Default::default()));
        for _ in 0..4096 {
            if publication.terminal_is_empty() { break; }
            let demand = publication.retirement_demands(4096).unwrap();
            let turn = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
            semio_framework_value_clone_source_testing::drive::warm();
            let poll = semio_framework_value_clone_source_testing::drive::drive(turn.retained_grant(), 1 << 20, |effect| publication.close_step(turn.maximum_copy_bytes, effect));
            match poll.result.unwrap() {
                semio_framework_value::retained_clone::RetainedCloneStep::Complete(_) => break,
                semio_framework_value::retained_clone::RetainedCloneStep::Progress(progress) => assert!(progress.fits(turn.retained_grant())),
            }
        }
        assert!(publication.terminal_is_empty());
    }
}

#[test]
fn preview_partition_matches_language_neutral_json_oracle() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪟️preview/🔣️.json")).expect("fixture");
    let mut typed = BTreeMap::<String, Block3dWorldWindowTransient>::new();
    let mut oracle = serde_json::Map::new();
    for step in fixture["steps"].as_array().expect("steps") {
        let window_id = step["windowId"].as_str().expect("window id").to_string();
        let preview = serde_json::from_value::<Option<Block3dBrushPreview>>(step["preview"].clone()).expect("preview");
        let mutation = Block3dWorldWindowTransientMutation::from(SetBrushPreview { preview });
        let state = typed.entry(window_id.clone()).or_default();
        *state = protocol::apply_diff_cold(::semio_os_kernel::ColdMutation::diff(&mutation, state).diff(), state).expect("valid transient diff");
        oracle.insert(window_id, step["preview"].clone());
        semio_os_store_test_support::assert_op_text_binary_equivalence(&mutation);
    }
    let typed = typed.into_iter().map(|(window_id, state)| (window_id, serde_json::to_value(state.brush_preview).expect("typed preview"))).collect::<serde_json::Map<_, _>>();
    assert_eq!(serde_json::Value::Object(typed), fixture["expected"]);
    assert_eq!(serde_json::Value::Object(oracle), fixture["expected"]);
}

#[test]
fn block3d_world_preview_codecs_and_inverse_match_neutral_vectors() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔀️codec/🔣️.json")).unwrap();
    for row in oracle["cases"].as_array().unwrap() {
        let before: Block3dWorldWindowTransient = semio_framework_pack_json::from_json_str(&row["before"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let expected: Block3dWorldWindowTransient = semio_framework_pack_json::from_json_str(&row["after"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let operation: Block3dWorldWindowTransientMutation = SetBrushPreview { preview: expected.brush_preview.clone() }.into();
        let outcome = operation.diff(&before);
        assert!(outcome.messages().is_empty());
        let applied = protocol::apply_diff_cold(outcome.diff(), &before).unwrap();
        assert_eq!(applied, expected);
        let encoded: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&applied)).unwrap();
        assert_eq!(encoded, row["after"]);
        assert_eq!(Block3dWorldWindowTransient::parse_dsl(&applied.print_dsl()).unwrap(), applied);
        let packed = applied.encode_pack_with(&Default::default()).unwrap();
        assert_eq!(Block3dWorldWindowTransient::decode_pack_with(&packed, &Default::default()).unwrap(), applied);
        let operation_wire = semio_framework_pack_json::to_json_string(&operation);
        let independent: serde_json::Value = serde_json::from_str(&operation_wire).unwrap();
        assert_eq!(semio_framework_pack_json::from_json_str::<Block3dWorldWindowTransientMutation>(&serde_json::to_string(&independent).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap(), operation);
        assert_eq!(Block3dWorldWindowTransientMutation::parse_op(&operation.print_op()).unwrap(), operation);
        assert_eq!(Block3dWorldWindowTransientMutation::decode_op(&operation.encode_op().unwrap()).unwrap(), operation);
        let mut restored = applied;
        for inverse in operation.inverse(&before).expect("valid retained mutation inverse fixture") {
            restored = protocol::apply_diff_cold(inverse.diff(&restored).diff(), &restored).unwrap();
        }
        assert_eq!(restored, before);
    }
}
