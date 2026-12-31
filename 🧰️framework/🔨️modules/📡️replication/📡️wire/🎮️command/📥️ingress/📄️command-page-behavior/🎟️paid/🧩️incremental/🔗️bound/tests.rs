//! 🧪️ Funded scope and cancellation checks for the bound incremental page.
use super::*;
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
use semio_framework_value_clone_source_testing::{FixtureSource, drive};
use semio_framework_value_testing_allocator::observe_retirement_allocations;

#[test]
fn bound_page_retires_the_same_backing_at_each_fixture_cut() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../🧪️tests/🧫️fixtures/🧩️incremental-page/🔣️.json"
    )).unwrap();
    let number = |name: &str| fixture[name].as_u64().unwrap() as usize;
    let input: Vec<u8> = (0..number("sourceLength"))
        .map(|index| (index % number("modulus") + number("offset")) as u8)
        .collect();
    let original = FixtureSource::from_owner(input);
    let source = original.borrow().project(0, Vec::as_slice);
    let page_bytes = number("pageBytes");
    let work = number("work") as u64;
    let grant = RetainedCloneGrant {
        maximum_items: 1,
        maximum_copy_bytes: page_bytes,
        maximum_capacity_bytes: page_bytes,
        maximum_release_bytes: page_bytes,
        maximum_depth: 1,
    };
    drive::warm();
    for cut in fixture["cancelAfter"].as_array().unwrap() {
        let mut bound = BoundPartialFixedCommandPage::new(source);
        let (birth, allocated) = observe_retirement_allocations(|| drive::drive(grant, work, |effect| {
            RetainedWorkPoll::Complete(bound.birth_step(effect)).map_err(Into::into)
        }));
        assert!(matches!(birth.result.unwrap(), RetainedCloneStep::Complete(_)));
        assert_eq!(allocated, (page_bytes, 0));
        let identity = bound.backing_identity().unwrap();
        for _ in 0..cut.as_u64().unwrap() {
            let prefix = bound.initialized();
            let (fill, heap) = observe_retirement_allocations(|| drive::drive(grant, work, |effect| {
                RetainedWorkPoll::Complete(bound.fill_step(effect)).map_err(Into::into)
            }));
            assert!(fill.result.is_ok());
            assert!(bound.initialized() > prefix);
            assert_eq!(bound.backing_identity(), Some(identity));
            assert_eq!(heap, (0, 0));
        }
        let denied = RetainedCloneGrant { maximum_release_bytes: page_bytes - 1, ..grant };
        let (intent, heap) = observe_retirement_allocations(|| drive::drive(denied, work, |effect| {
            RetainedWorkPoll::Complete(bound.close_step(effect)).map_err(Into::into)
        }));
        assert!(matches!(intent.result.unwrap(), RetainedCloneStep::Progress(_)));
        assert_eq!(bound.backing_identity(), Some(identity));
        assert_eq!(heap, (0, 0));
        let (closed, heap) = observe_retirement_allocations(|| drive::drive(grant, work, |effect| {
            RetainedWorkPoll::Complete(bound.close_step(effect)).map_err(Into::into)
        }));
        assert!(matches!(closed.result.unwrap(), RetainedCloneStep::Complete(_)));
        assert_eq!(heap, (0, page_bytes));
        assert!(bound.backing_identity().is_none());
    }
}

#[test]
fn published_page_survives_sender_cancellation_at_fixture_boundaries() {
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../🧪️tests/🧫️fixtures/🧩️incremental-page/📏️publication.json"
    )).unwrap();
    let number = |name: &str| fixture[name].as_u64().unwrap() as usize;
    let page_bytes = number("pageBytes");
    let work = number("work") as u64;
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: page_bytes, maximum_capacity_bytes: page_bytes, maximum_release_bytes: page_bytes, maximum_depth: 1 };
    drive::warm();
    for case in fixture["cases"].as_array().unwrap() {
        let input: Vec<u8> = (0..case["length"].as_u64().unwrap() as usize)
            .map(|index| (index % number("modulus") + number("offset")) as u8).collect();
        let mut original = FixtureSource::from_owner(input.clone());
        {
            let mut bound = BoundPartialFixedCommandPage::new(original.borrow().project(0, Vec::as_slice));
            let birth = drive::drive(grant, work, |effect| RetainedWorkPoll::Complete(bound.birth_step(effect)).map_err(Into::into));
            assert!(matches!(birth.result.unwrap(), RetainedCloneStep::Complete(_)));
            let identity = bound.backing_identity().unwrap();
            for _ in 0..64 {
                if bound.initialized() == page_bytes { break; }
                let fill = drive::drive(grant, work, |effect| RetainedWorkPoll::Complete(bound.fill_step(effect)).map_err(Into::into));
                assert!(fill.result.is_ok());
            }
            assert_eq!(bound.initialized(), page_bytes);
            let mut output = None;
            let finish = drive::drive(grant, work, |effect| RetainedWorkPoll::Complete(bound.finish_step(&mut output, effect)).map_err(Into::into));
            assert!(matches!(finish.result.unwrap(), RetainedCloneStep::Complete(_)));
            assert!(bound.backing_identity().is_none());
            let (cancel, heap) = observe_retirement_allocations(|| drive::drive(grant, work, |effect| RetainedWorkPoll::Complete(bound.close_step(effect)).map_err(Into::into)));
            assert!(matches!(cancel.result.unwrap(), RetainedCloneStep::Complete(_)));
            assert_eq!(heap, (0, 0));
            let page = output.unwrap();
            assert_eq!(page.as_slice().as_ptr(), identity);
            assert_eq!(page.as_slice(), input.as_slice());
            let mut owner = ControlledRetirement::retain(page);
            for _ in 0..10000 {
                if owner.terminal_is_empty() { break; }
                let demand = owner.next_demand(page_bytes).unwrap();
                let release = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
                let (turn, heap) = observe_retirement_allocations(|| drive::drive(release, work, |effect| owner.step(release.maximum_copy_bytes, effect)));
                let step = turn.result.unwrap();
                assert_eq!(heap, (step.progress().retained_capacity_bytes, step.progress().released_bytes));
            }
            assert!(owner.terminal_is_empty());
        }
        for _ in 0..10000 { if original.terminal_is_empty() { break; } original.close_once().unwrap(); }
        assert!(original.terminal_is_empty());
    }
    let mut original = FixtureSource::from_owner(vec![0u8; number("refusedLength")]);
    assert!(BoundPartialFixedCommandPage::new(original.borrow().project(0, Vec::as_slice)).birth_demand().is_err());
    for _ in 0..10000 { if original.terminal_is_empty() { break; } original.close_once().unwrap(); }
    assert!(original.terminal_is_empty());
}
