//! 🧬️ Native Puzzle2d cloning consumes the authored corpus under exact grants.
use crate::standards::v1::subsets::any::schema::testkit as test_source_custody;

use crate::standards::v1::subsets::any::schema::snapshot::Puzzle2dSnapshot;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::retained_clone::RetainedClone;
use semio_framework_value::retained_clone::RetainedCloneCursor;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_framework_value::retained_clone::RetainedCloneStep;
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use std::sync::Arc;

fn settle_clone<T: RetainedClone, C: RetainedCloneCursor<T>>(cursor: &mut C, bytes: usize) {
    test_source_custody::begin_close(cursor);
    for _ in 0..1_000_000 {
        if cursor.terminal_is_empty() { return; }
        let copy=cursor.next_close_copy_byte_demand().unwrap();
        let capacity=cursor.next_close_capacity_byte_demand(copy).unwrap();
        let release=cursor.next_close_release_byte_demand().unwrap();
        let depth=cursor.next_close_depth_demand().unwrap();
        assert!(copy<=bytes&&capacity<=bytes&&release<=bytes&&copy+capacity+release<=4096&&depth<=128);
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity,maximum_release_bytes:release,maximum_depth:depth};
        let (zero,allocation)=semio_framework_trace::observe_heap_allocations_on_this_thread(||test_source_custody::close_turn(RetainedCloneGrant::default(), |effect| cursor.close_step(4096, effect)).unwrap());
        assert_eq!(zero.progress(),Default::default());assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0));
        let (result,allocation)=semio_framework_trace::observe_heap_allocations_on_this_thread(||test_source_custody::close_turn(grant, |effect| cursor.close_step(4096, effect)));
        let step=result.unwrap();assert!(!allocation.overflowed);assert!(allocation.requested_bytes<=step.progress().retained_capacity_bytes&&allocation.released_bytes<=step.progress().released_bytes,"native cursor close exceeded actual admitted layout: {allocation:?}, {step:?}");
        assert!(step.progress().fits(grant));assert!(step.progress().copied_bytes+step.progress().retained_capacity_bytes+step.progress().released_bytes<=4096);
    }
    panic!("Puzzle2d clone retained owners after granted close");
}

fn settle_snapshot<T: RetireOwned>(snapshot: T, bytes: usize) {
    let (retirement,allocation)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ControlledRetirement::new(snapshot));
    assert!(!allocation.overflowed);assert_eq!(allocation.requested_bytes,0);assert_eq!(allocation.released_bytes,0);
    let mut retirement=match retirement { Ok(owner)=>owner,Err((error,_))=>panic!("{error:?}") };
    for _ in 0..1_000_000 {
        if retirement.terminal_is_empty() { return; }
        let copy=retirement.next_copy_byte_demand().unwrap();
        let capacity=retirement.next_capacity_byte_demand(copy).unwrap();
        let release=retirement.next_release_byte_demand().unwrap();
        let depth=retirement.next_depth_demand().unwrap();
        assert!(copy<=bytes&&capacity<=bytes&&release<=bytes&&copy+capacity+release<=4096&&depth<=128);
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity,maximum_release_bytes:release,maximum_depth:depth};
        let (result,allocation)=semio_framework_trace::observe_heap_allocations_on_this_thread(||test_source_custody::close_turn(grant, |effect| retirement.step(4096, effect)));
        let step=result.unwrap();assert!(!allocation.overflowed);assert!(allocation.requested_bytes<=step.progress().retained_capacity_bytes&&allocation.released_bytes<=step.progress().released_bytes,"native owner close exceeded actual admitted layout: {allocation:?}, {step:?}");
        assert!(step.progress().fits(grant));assert!(step.progress().copied_bytes+step.progress().retained_capacity_bytes+step.progress().released_bytes<=4096);
    }
    panic!("Puzzle2d cloned snapshot retained owners after granted close");
}

#[test]
fn history_edit_puzzle2d_retained_snapshot_clone_preserves_native_ownership_and_cancellation() {
    let corpus: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/📸️snapshot/🧬️retained-clone/🔣️.json")).unwrap();
    let original: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let controls = &corpus["control"];
    let grant = RetainedCloneGrant {
        maximum_items: controls["maximumItems"].as_u64().unwrap() as usize,
        maximum_copy_bytes: controls["maximumCopyBytes"].as_u64().unwrap() as usize,
        maximum_capacity_bytes: controls["maximumCapacityBytes"].as_u64().unwrap() as usize,
        maximum_depth: controls["maximumDepth"].as_u64().unwrap() as usize, maximum_release_bytes: controls["maximumReleaseBytes"].as_u64().unwrap() as usize };
    for journey in ["empty", "nested", "largeUtf8", "largeNodes", "nestedHandles", "nestedCatalogs", "cancelDuringCopy"] {
        let mut snapshot = if journey == "empty" { Puzzle2dSnapshot::default() } else { serde_json::from_value::<Puzzle2dSnapshot>(original["snapshot"].clone()).unwrap() };
        if journey == "largeUtf8" { snapshot.nodes[0].text = Some("😀".repeat(controls["largeTextScalars"].as_u64().unwrap() as usize).into()); }
        let length = controls["largeCollectionItems"].as_u64().unwrap() as usize;
        if journey == "largeNodes" { snapshot.nodes = (0..length).map(|index| { let mut node = snapshot.nodes[0].clone(); node.id = format!("node-{index}").into(); node }).collect(); }
        if journey == "nestedHandles" { snapshot.nodes[0].handles = (0..length).map(|index| crate::standards::v1::subsets::any::schema::records::Puzzle2dHandle { id: format!("handle-{index}").into(), ..Default::default() }).collect(); }
        if journey == "nestedCatalogs" { snapshot.meta.kind_catalogs.as_mut().unwrap().nodes[0].representations[0].tags = (0..length).map(|index| format!("tag-{index}").into()).collect(); }
        let expected = serde_json::to_value(&snapshot).unwrap();
        let owner = Arc::new(snapshot);
        let mut source = crate::standards::v1::subsets::any::schema::testkit::admit_source(Arc::clone(&owner));
        let (mut cursor,allocation)=semio_framework_trace::observe_heap_allocations_on_this_thread(Puzzle2dSnapshot::retained_clone_cursor);
        assert!(!allocation.overflowed);assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0),"native snapshot cursor constructor must be allocation-free: {allocation:?}");
        let (result,allocation)=semio_framework_trace::observe_heap_allocations_on_this_thread(||test_source_custody::advance(&mut cursor, source.borrow(), controls["maximumCopyBytes"].as_u64().unwrap() as usize, 4096, RetainedCloneGrant::default()));
        let zero=result.unwrap();assert_eq!(allocation.requested_bytes,0);assert_eq!(allocation.released_bytes,0);
        assert_eq!(zero.progress(), RetainedCloneProgress::default());
        let mut completed = false;
        let mut totals = [0usize; 4];
        for turn in 0usize..1_000_000 {
            let turn_grant = match turn % 3 { 0 => RetainedCloneGrant::one_capacity_turn(grant.maximum_capacity_bytes, grant.maximum_depth), 1 => RetainedCloneGrant::one_payload_turn(grant.maximum_copy_bytes, grant.maximum_depth), _ => RetainedCloneGrant::one_release_turn(grant.maximum_release_bytes, grant.maximum_depth) };
            let (result,allocation)=semio_framework_trace::observe_heap_allocations_on_this_thread(||test_source_custody::advance(&mut cursor, source.borrow(), controls["maximumCopyBytes"].as_u64().unwrap() as usize, 4096, turn_grant));
            let step=result.unwrap();
            if turn < 8 || turn == 999_999 { eprintln!("[DEBUG] snapshot clone {journey} turn={turn} step={step:?} turn_grant={turn_grant:?} demand={:?}", cursor.advance_demands(source.borrow(), controls["maximumCopyBytes"].as_u64().unwrap() as usize, 4096)); }
            let progress = step.progress();
            totals[0] += progress.copied_items; totals[1] += progress.copied_bytes; totals[2] += progress.retained_capacity_bytes; totals[3] += progress.released_bytes;
            if journey == "largeNodes" && ((turn >= 1023 && (turn + 1).is_power_of_two()) || turn == 999999) {  }
            assert!(!allocation.overflowed);assert!(allocation.requested_bytes<=step.progress().retained_capacity_bytes,"{journey}: actual allocation requests {} exceed admitted retained capacity {}",allocation.requested_bytes,step.progress().retained_capacity_bytes);
            assert!(allocation.released_bytes<=step.progress().released_bytes,"native clone released unadmitted layout bytes: {allocation:?}");
            assert!(step.progress().fits(turn_grant));
            assert!(step.progress().copied_bytes + step.progress().retained_capacity_bytes + step.progress().released_bytes <= controls["maximumTurnBytes"].as_u64().unwrap() as usize);
            if journey == "cancelDuringCopy" && turn + 1 == controls["cancelAfterTurns"].as_u64().unwrap() as usize { break; }
            if matches!(step, RetainedCloneStep::Complete(_)) { completed = true; break; }
        }
        assert_eq!(serde_json::to_value(owner.as_ref()).unwrap(), expected);
        if journey == "cancelDuringCopy" {
            assert!(!completed);
            settle_clone::<Puzzle2dSnapshot, _>(&mut cursor, grant.maximum_capacity_bytes);
            assert!(test_source_custody::take(&mut cursor).is_none());
        } else {
            assert!(completed, "{journey}: clone did not complete within its exact grants");
            let cloned = test_source_custody::take(&mut cursor).unwrap();
            assert_eq!(serde_json::to_value(&cloned).unwrap(), expected);
            assert!(test_source_custody::take(&mut cursor).is_none());
            settle_clone::<Puzzle2dSnapshot, _>(&mut cursor, grant.maximum_capacity_bytes);
            settle_snapshot(cloned, grant.maximum_capacity_bytes);
        }
        assert!(cursor.terminal_is_empty());
        crate::standards::v1::subsets::any::schema::testkit::close_source(&mut source);
        assert_eq!(serde_json::to_value(owner.as_ref()).unwrap(),expected);
    }
}


#[test]
fn history_edit_puzzle2d_borrowed_mutations_clone_every_authored_leaf_with_exact_retirement() {
    use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations");
    let corpus: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/📸️snapshot/🧬️retained-clone/🔣️.json")).unwrap();
    let controls = &corpus["control"];
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: controls["maximumCopyBytes"].as_u64().unwrap() as usize, maximum_capacity_bytes: controls["maximumCapacityBytes"].as_u64().unwrap() as usize, maximum_depth: 64, maximum_release_bytes: controls["maximumReleaseBytes"].as_u64().unwrap() as usize };
    let mut kinds = std::collections::BTreeSet::new();
    let mut count = 0;
    fn authored_inputs(directory: &std::path::Path, inputs: &mut Vec<std::path::PathBuf>) {
        let mut entries: Vec<_> = std::fs::read_dir(directory).unwrap().map(|entry| entry.unwrap().path()).filter(|path| path.is_dir()).collect();
        entries.sort();
        for path in entries {
            let input = path.join("🦠️mutation/🔣️.json");
            if input.is_file() { inputs.push(input); } else { authored_inputs(&path, inputs); }
        }
    }
    let mut inputs = Vec::new();
    authored_inputs(&root, &mut inputs);
    {
        for input in inputs {
            let text = std::fs::read_to_string(input).unwrap();
            let Ok(original) = serde_json::from_str::<Puzzle2dMutation>(&text) else { continue; };
            let expected = serde_json::to_value(&original).unwrap();
            kinds.insert(expected["mutation"].as_str().unwrap().to_owned());
            let mut authority = crate::standards::v1::subsets::any::schema::testkit::admit();
            let (mut cursor,allocation)=semio_framework_trace::observe_heap_allocations_on_this_thread(Puzzle2dMutation::retained_clone_cursor);
            assert!(!allocation.overflowed);assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0),"native mutation cursor constructor must be allocation-free: {allocation:?}");
            let (result,allocation)=semio_framework_trace::observe_heap_allocations_on_this_thread(||test_source_custody::advance(&mut cursor, authority.borrow(&original), controls["maximumCopyBytes"].as_u64().unwrap() as usize, 4096, RetainedCloneGrant::default()));
            assert_eq!(result.unwrap().progress(),RetainedCloneProgress::default());assert_eq!(allocation.requested_bytes,0);assert_eq!(allocation.released_bytes,0);
            let mut complete = false;
            for turn in 0..1_000_000 {
                let turn_grant = match turn % 3 { 0 => RetainedCloneGrant::one_capacity_turn(grant.maximum_capacity_bytes, grant.maximum_depth), 1 => RetainedCloneGrant::one_payload_turn(grant.maximum_copy_bytes, grant.maximum_depth), _ => RetainedCloneGrant::one_release_turn(grant.maximum_release_bytes, grant.maximum_depth) };
                let (result,allocation)=semio_framework_trace::observe_heap_allocations_on_this_thread(||test_source_custody::advance(&mut cursor, authority.borrow(&original), controls["maximumCopyBytes"].as_u64().unwrap() as usize, 4096, turn_grant));
                let step=result.unwrap();
                if turn < 6 || turn == 999_999 { eprintln!("[DEBUG] mutation clone turn={turn} step={step:?} turn_grant={turn_grant:?} demand={:?}", cursor.advance_demands(authority.borrow(&original), controls["maximumCopyBytes"].as_u64().unwrap() as usize, 4096)); }
                assert!(!allocation.overflowed);assert!(allocation.requested_bytes<=step.progress().retained_capacity_bytes,"native borrowed mutation allocation requests {} exceed admitted capacity {}",allocation.requested_bytes,step.progress().retained_capacity_bytes);
                assert!(allocation.released_bytes<=step.progress().released_bytes,"native clone released unadmitted layout bytes: {allocation:?}");
            assert!(step.progress().fits(turn_grant));
                assert!(step.progress().copied_bytes + step.progress().retained_capacity_bytes + step.progress().released_bytes <= 4096);
                if matches!(step, RetainedCloneStep::Complete(_)) { complete = true; break; }
            }
            assert!(complete, "authored borrowed mutation did not complete");
            let owned = test_source_custody::take(&mut cursor).unwrap();
            assert_eq!(serde_json::to_value(&owned).unwrap(), expected);
            assert_eq!(serde_json::to_value(&original).unwrap(), expected);
            assert!(test_source_custody::take(&mut cursor).is_none());
            settle_clone::<Puzzle2dMutation, _>(&mut cursor, grant.maximum_capacity_bytes);
            settle_snapshot(owned, grant.maximum_capacity_bytes);
            crate::standards::v1::subsets::any::schema::testkit::close(&mut authority);
            count += 1;
        }
    }
    assert_eq!(kinds.len(), corpus["mutationOwners"].as_array().unwrap().len() - 1);
    for cancelled in [false, true] {
        let original = Puzzle2dMutation::EditNodeText(crate::standards::v1::subsets::any::schema::mutations::EditNodeText { id: "owned".into(), new_text: Some("😀".repeat(4096).into()) });
        let swapped = original.clone();
        let mut authority = crate::standards::v1::subsets::any::schema::testkit::admit();
        let (mut cursor,allocation)=semio_framework_trace::observe_heap_allocations_on_this_thread(Puzzle2dMutation::retained_clone_cursor);
            assert!(!allocation.overflowed);assert_eq!((allocation.requested_bytes,allocation.released_bytes),(0,0),"native mutation cursor constructor must be allocation-free: {allocation:?}");
        let grant = RetainedCloneGrant { maximum_copy_bytes: 4, ..grant };
        for turn in 0..controls["cancelAfterTurns"].as_u64().unwrap() {
            let turn_grant=match turn % 3 { 0 => RetainedCloneGrant::one_capacity_turn(grant.maximum_capacity_bytes,grant.maximum_depth), 1 => RetainedCloneGrant::one_payload_turn(grant.maximum_copy_bytes,grant.maximum_depth), _ => RetainedCloneGrant::one_release_turn(grant.maximum_release_bytes,grant.maximum_depth) };
            let (result,allocation)=semio_framework_trace::observe_heap_allocations_on_this_thread(||test_source_custody::advance(&mut cursor, authority.borrow(&original), 4, 4096, turn_grant));
            let step=result.unwrap();assert!(!allocation.overflowed);assert!(allocation.requested_bytes<=step.progress().retained_capacity_bytes);
            assert!(!matches!(step, RetainedCloneStep::Complete(_)));
            assert!(allocation.released_bytes<=step.progress().released_bytes,"native clone released unadmitted layout bytes: {allocation:?}");
            assert!(step.progress().fits(turn_grant));
        }
        if !cancelled { assert!(test_source_custody::advance(&mut cursor, authority.borrow(&swapped), 4, 4096, grant).is_err()); }
        settle_clone::<Puzzle2dMutation, _>(&mut cursor, grant.maximum_capacity_bytes);
        assert!(cursor.terminal_is_empty());
        assert!(test_source_custody::take(&mut cursor).is_none());
        crate::standards::v1::subsets::any::schema::testkit::close(&mut authority);
    }
}
