//! 🧪️ Writer partial updates retain unrelated fields and construct with one-byte copy grants.

use crate::editor::writer::modes::edit::windows::main::transient::{publication};
use crate::editor::writer::modes::edit::windows::main::transient::*;
use semio_plugin::WindowTransientOwner;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_job::{OriginalRetirementPump, OriginalRetirementTurn};
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneStep, RetainedWorkPoll};

/// 💳️ Funds one publication retirement action from an exact test loan.
fn retirement_turn(turn: &mut OriginalRetirementTurn, grant: RetainedCloneGrant, close: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll) -> RetainedCloneStep {
    let (poll, _) = turn.with_effect(|effect| close(&mut effect.nested(grant))).unwrap().expect("writer retirement admitted");
    match poll {
        RetainedWorkPoll::Complete(turn) => turn.result.expect("writer retirement step"),
        RetainedWorkPoll::Pending { .. } => RetainedCloneStep::Progress(Default::default()),
    }
}

fn close_publication(turn: &mut OriginalRetirementTurn, publication: &mut store::ArtifactEphemeralOneItemPublication<WriterMainWindowTransient, WriterMainWindowTransientMutation>) {
    publication.begin_close();
    let body = semio_plugin::PLUGIN_SELF_FUNDED_BODY_BYTES;
    for _ in 0..65_536 {
        if publication.terminal_is_empty() {
            return;
        }
        let demand = publication.retirement_demands(body).expect("Writer publication close quote");
        let grant = semio_plugin::plugin_self_funded_grant(demand, body);
        let step = retirement_turn(turn, grant, |effect| publication.close_step(body, effect));
        assert!(step.progress().fits(grant) && step.progress().copied_items <= 1);
    }
    assert!(publication.terminal_is_empty());
}

#[test]
fn writer_window_state_partial_construction_preserves_large_utf8_and_cancels() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/✒️main/🫧️transient/🧪️tests/🧫️fixtures/🧩️partial/🔣️.json")).unwrap();
    let text = fixture["payload"]["text"].as_str().unwrap().repeat(fixture["payload"]["repeat"].as_u64().unwrap() as usize);
    assert_eq!(text.len(), fixture["payload"]["utf8Bytes"].as_u64().unwrap() as usize);
    let owners = WriterMainWindowTransientOwner::build_owners();
    for row in fixture["cases"].as_array().unwrap() {
        for cancel in [false, true] {
            let mut before = fixture["base"].clone();
            before["engagementInput"] = text.clone().into();
            let base: WriterMainWindowTransient = semio_framework_pack_json::from_json_str(&before.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            let mutation: WriterMainWindowTransientMutation = semio_framework_pack_json::from_json_str(&row["mutation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            let mut accepted = |_| true;
            let mut receiving = semio_framework_value::NativeDecodeControl::new(1 << 20, &mut accepted);
            let mut pump = OriginalRetirementPump::new().turn(1 << 16, u64::MAX, || Some(0), RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 16, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 }).unwrap();
            let mut state = store::TransientStore::<_, WriterMainWindowTransientMutation>::new(base);
            let mut publication = state.begin_publish_one_leased(semio_framework_job::OperationId(1), 0, mutation, owners.preparation.as_ref(), owners.state_retirement.clone()).unwrap();
            let zero = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 0, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
            assert!(matches!(state.advance_publish_one(&mut publication, zero, &mut receiving).unwrap(), store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Blocked));
            assert_eq!(publication.progress().completed_bytes, 0);
            let grant = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 1, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
            for turn in 0..32_768 {
                let previous = publication.progress();
                let step = state.advance_publish_one(&mut publication, grant, &mut receiving).unwrap();
                let next = publication.progress();
                assert!(next.completed_bytes - previous.completed_bytes <= 1);
                assert!(next.completed_items - previous.completed_items <= 1);
                if cancel && turn == 1 { assert!(state.cancel_publish_one(&mut publication)); break; }
                if matches!(step, store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(..)) { assert!(publication.acknowledge()); break; }
            }
            let expected = if cancel { before } else {
                let mut expected = before;
                for (key, value) in row["patch"].as_object().unwrap() { expected[key] = value.clone(); }
                assert_eq!(publication.progress().completed_bytes, row["copiedBytes"].as_u64().unwrap());
                expected
            };
            assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(state.current_root().as_ref())).unwrap(), expected);
            close_publication(&mut pump, &mut publication);
        }
    }
}
