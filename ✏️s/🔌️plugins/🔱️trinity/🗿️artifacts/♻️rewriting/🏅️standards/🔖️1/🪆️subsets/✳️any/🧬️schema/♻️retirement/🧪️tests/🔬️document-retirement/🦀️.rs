use crate::standards::v1::subsets::any::schema::model::LayoutPoint;
use crate::standards::v1::subsets::any::schema::mutations::set_rule_layout_points::RuleLayoutPlacement;
use crate::standards::v1::subsets::any::schema::rule::*;
use crate::standards::v1::subsets::any::schema::snapshot::*;
use semio_framework_job::OriginalRetirementPump;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneStep};
use semio_framework_value::retirement::arc_custody::ArcLease;
use semio_framework_value::retirement::{admit_owned_retirement, controlled::controlled_retirement_birth_demand};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedWorkPoll};

const BODY: usize = semio_plugin::PLUGIN_SELF_FUNDED_BODY_BYTES;

fn admit<T: semio_framework_value::RetireOwned>(value: T) -> Box<dyn ErasedSnapshotRetirement> {
    let birth = semio_plugin::plugin_self_funded_grant(controlled_retirement_birth_demand(&value).expect("rewriting retirement birth quote"), BODY);
    let mut original = Some(value);
    let (turn, _) = OriginalRetirementPump::new().turn(8, u64::MAX, || Some(0), birth).expect("rewriting retirement birth turn").with_effect(|effect| admit_owned_retirement(&mut original, effect)).expect("rewriting retirement birth effect").expect("funded rewriting retirement birth");
    let (owner, receipt) = turn.result.expect("rewriting retirement admission").expect("rewriting retirement owner");
    assert!(receipt.fits(birth));
    owner
}

fn close(owner: &mut Box<dyn ErasedSnapshotRetirement>, grant: RetainedCloneGrant) -> Option<RetainedCloneStep> {
    let work = owner.next_computational_work(BODY).expect("rewriting retirement work quote");
    let (poll, _) = OriginalRetirementPump::new().turn(work.max(1), u64::MAX, || Some(0), grant).expect("rewriting retirement turn").with_effect(|effect| owner.close_step(BODY, effect)).expect("rewriting retirement effect").expect("funded rewriting retirement turn");
    match poll {
        RetainedWorkPoll::Complete(turn) => Some(turn.result.expect("bounded rewriting retirement")),
        RetainedWorkPoll::Pending { .. } => None,
    }
}

fn drain(mut owner: Box<dyn ErasedSnapshotRetirement>, items: usize) -> usize {
    let mut released = 0;
    for _ in 0..100_000 {
        if owner.terminal_is_empty() {
            return released;
        }
        let demand = owner.next_demand(BODY).unwrap();
        let grant = RetainedCloneGrant { maximum_items: items, ..semio_plugin::plugin_self_funded_grant(demand, BODY) };
        let Some(step) = close(&mut owner, grant) else { continue };
        let progress = step.progress();
        assert!(progress.fits(grant) && progress.copied_items <= items);
        released += progress.released_bytes;
        if matches!(step, RetainedCloneStep::Complete(_)) {
            assert!(owner.terminal_is_empty());
            return released;
        }
    }
    panic!("document retirement did not reach terminal emptiness");
}

#[test]
fn rewriting_window_config_document_retirement_respects_exact_grants() {
    let fixture: serde_json::Value = serde_json::from_str(runtime_fixture_text("../../../../🧪️tests/🧫️fixtures/♻️retirement/🔣️.json")).unwrap();
    for budget in fixture["budgets"].as_array().unwrap() {
        let items = budget["items"].as_u64().unwrap() as usize;
        for row in fixture["snapshots"].as_array().unwrap() {
            let value = crate::standards::v1::subsets::any::io::text::snapshot::decode_rewriting_snapshot_json(&row["value"].to_string()).unwrap();
            let root = std::sync::Arc::new(value.clone());
            let shared = drain(admit(ArcLease::new(std::sync::Arc::clone(&root))), items);
            assert_eq!(std::sync::Arc::strong_count(&root), 1, "a live alias gives back only its own handle");
            assert_eq!(*root, value, "a live alias leaves the document untouched");
            let last = drain(admit(ArcLease::new(root)), items);
            assert_eq!(drain(admit(ArcLease::new(std::sync::Arc::new(value.clone()))), items), last);
            let owned = drain(admit(value), items);
            assert!(shared < last && owned <= last, "only the last alias releases the document: {shared} {owned} {last}");
        }
        for row in fixture["mutations"].as_array().unwrap() {
            let value = crate::standards::v1::subsets::any::io::text::mutations::decode_rewriting_mutation_json(&row["value"].to_string()).unwrap();
            assert!(drain(admit(value), items) > 0);
        }
    }
}

fn runtime_fixture_text(relative: &str) -> &'static str {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    Box::leak(std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display())).into_boxed_str())
}
