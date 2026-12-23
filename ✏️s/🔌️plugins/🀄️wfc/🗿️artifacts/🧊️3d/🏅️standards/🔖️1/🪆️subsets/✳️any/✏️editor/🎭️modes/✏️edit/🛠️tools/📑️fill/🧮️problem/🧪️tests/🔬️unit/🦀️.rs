//! 🧪️ The fill problem: restrictions narrow the engine's domains, a scoped run collapses only its slots and holds the rest.

use crate::editor::wfc3d::modes::edit::tools::fill::problem::{Wfc3dRunScopes, Wfc3dShownAssignments};
use crate::editor::wfc3d::modes::edit::tools::fill::{decode_fill_payload, Wfc3dFillRunJob, Wfc3dFillTickPayload};
use crate::Wfc3dSnapshot;
use semio_framework_job::{Generation, JobOutcomeBorrow};
use semio_framework_tool_run::{ToolRunId, ToolRunIdentity, ToolRunTick};
use semio_plugin::ToolRunJobPort;
use semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver;
use std::sync::Arc;

/// 🏁️ The final payload of one whole run of `instance` over `document`.
fn finished(instance: u32, document: &Wfc3dSnapshot) -> Wfc3dFillTickPayload {
    let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: instance, run: 1 }, [3; 32]);
    let mut job = Wfc3dFillRunJob::new(identity, Arc::new(document.clone()), ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    for _ in 0..500_000 {
        let bytes = driver.step(&mut job, 1, |outcome| match outcome {
            Some(JobOutcomeBorrow::PreviewReady { payload, .. }) => Some((0..payload.page_count()).flat_map(|index| payload.page(index).expect("page").to_vec()).collect::<Vec<_>>()),
            _ => None,
        });
        let payload = bytes.and_then(|bytes| ToolRunTick::decode(&bytes).expect("tick decodes").payload).and_then(|payload| decode_fill_payload(&payload));
        if let Some(payload) = payload.filter(|payload| payload.done) {
            driver.close(&mut job);
            return payload;
        }
    }
    driver.close(&mut job);
    panic!("fill never finished");
}

fn tile_of<'a>(payload: &'a Wfc3dFillTickPayload, slot: &str) -> Option<&'a str> {
    payload.assignments.get(slot).and_then(Option::as_deref)
}

#[test]
fn a_restricted_slot_only_ever_takes_an_allowed_tile() {
    let mut document = crate::examples::two_room_corridor::snapshot();
    document.slots[0].pinned_tile_id = None;
    let free = finished(80_001, &document);
    let slot = document.slots[0].id.clone();
    let taken = tile_of(&free, &slot).expect("the free solve decides the slot").to_owned();
    let other = document.tiles.iter().map(|tile| tile.id.clone()).find(|tile| *tile != taken).expect("a second tile");
    document.slots[0].restricted_tile_ids = vec![other.clone()];
    let narrowed = finished(80_002, &document);
    assert!(narrowed.contradiction || tile_of(&narrowed, &slot) == Some(other.as_str()), "{:?}", narrowed.assignments);
}

#[test]
fn a_scoped_run_holds_every_shown_tile_outside_its_scope() {
    let document = crate::examples::tower_stack::snapshot();
    let whole = finished(80_003, &document);
    let shown = Wfc3dShownAssignments::get(80_003, &[3; 32]);
    assert_eq!(shown.len(), document.slots.len(), "a finished run remembers what it shows");
    assert!(Wfc3dShownAssignments::get(80_003, &[4; 32]).is_empty(), "another revision shows nothing");
    let scoped_slot = document.slots[0].id.clone();
    Wfc3dRunScopes::set(80_003, Some([scoped_slot.clone()].into()));
    let partial = finished(80_003, &document);
    Wfc3dRunScopes::set(80_003, None);
    assert!(Wfc3dRunScopes::get(80_003).is_none());
    assert!(!partial.contradiction);
    for slot in document.slots.iter().filter(|slot| slot.id != scoped_slot) {
        assert_eq!(tile_of(&partial, &slot.id), tile_of(&whole, &slot.id), "{}", slot.id);
    }
    assert!(tile_of(&partial, &scoped_slot).is_some());
}
