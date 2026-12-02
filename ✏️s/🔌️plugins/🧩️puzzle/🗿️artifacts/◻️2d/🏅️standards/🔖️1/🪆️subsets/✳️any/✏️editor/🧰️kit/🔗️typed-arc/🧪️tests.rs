//! 🪺️ The typed snapshot moves into the original backing and cancels with the exact receipt.

use super::*;
use semio_framework_trace::observe_heap_allocations_on_this_thread;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::{records::Puzzle2dNode, testkit};

#[test]
fn typed_arc_uses_the_same_backing_and_releases_only_empty_storage() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️cases.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut snapshot = Puzzle2dSnapshot::default();
        snapshot.nodes = vec![Puzzle2dNode { id: "original".into(), ..Default::default() }].into();
        let original_node = std::ptr::from_ref(snapshot.nodes.get(0).unwrap());
        let mut input = Some(snapshot);
        let mut output = None;
        let mut driver = Puzzle2dTypedArcPreparation::default();
        let mut backing = None;
        for (index, action) in case["actions"].as_array().unwrap().iter().enumerate() {
            let action = action.as_str().unwrap();
            let releasing = matches!(action, "release" | "shortRelease");
            let (demand, work) = if releasing { driver.release_demand() } else { driver.advance_demand(&input, &output).unwrap() };
            let mut grant = RetainedCloneGrant {
                maximum_items: 1, maximum_copy_bytes: demand.copy_bytes,
                maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes,
                maximum_depth: demand.depth,
            };
            if action == "shortAdvance" { grant.maximum_copy_bytes -= 1; }
            if action == "shortRelease" { grant.maximum_release_bytes -= 1; }
            let (turn, heap) = observe_heap_allocations_on_this_thread(|| testkit::run(grant, |effect| {
                if releasing { driver.release(effect) } else { driver.advance(&mut input, &mut output, effect) }
            }));
            let progress = turn.result.unwrap().progress();
            let denied = matches!(action, "shortAdvance" | "shortRelease");
            assert_eq!(turn.work, if denied { 0 } else { u128::from(work) });
            assert_eq!(heap.requested_bytes, progress.retained_capacity_bytes);
            assert_eq!(heap.released_bytes, progress.released_bytes);
            let state = match (input.is_some(), driver.storage.is_some(), output.is_some()) {
                (true, false, false) => "value",
                (true, true, false) => "backing",
                (false, false, true) => "published",
                _ => panic!("snapshot owners overlap or disappeared"),
            };
            let heap_action = if heap.requested_bytes != 0 { "allocate" } else if heap.released_bytes != 0 { "release" } else { "none" };
            assert_eq!(state, case["states"][index]);
            assert_eq!(heap_action, case["heap"][index]);
            if let Some(empty) = driver.storage.as_ref() { backing = Some(Arc::as_ptr(empty).cast::<Puzzle2dSnapshot>()); }
        }
        assert!(driver.terminal_is_empty());
        if let Some(ready) = output {
            assert_eq!(Some(Arc::as_ptr(&ready)), backing);
            assert_eq!(std::ptr::from_ref(ready.nodes.get(0).unwrap()), original_node);
        } else {
            assert_eq!(std::ptr::from_ref(input.unwrap().nodes.get(0).unwrap()), original_node);
        }
    }
}
