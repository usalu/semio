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
