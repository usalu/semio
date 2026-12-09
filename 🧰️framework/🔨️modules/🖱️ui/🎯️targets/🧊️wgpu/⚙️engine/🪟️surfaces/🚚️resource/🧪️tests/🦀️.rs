use super::*;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};

fn work(capacity: usize, copy: usize) -> RetainedWorkLedger {
    RetainedWorkLedger::new(RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: capacity, maximum_release_bytes: usize::MAX, maximum_depth: 8 })
}

#[test]
fn image_resource_keys_are_not_world_lane_carriers() {
    assert!(!is_world3d_lane_key("framework.resource.v1.0000000000000001.0000000000000002.1.1"));
    assert!(!is_world3d_lane_key("framework.scene.world3d.not-a-lane"));
    assert!(is_world3d_lane_key(semio_ui_scene::World3dSceneLane::Meshes.body_key()));
}

#[test]
fn accumulated_page_requires_paid_storage_and_verified_content() {
    let resource = WindowResource::new("window", "surface/lane/0", "héllo").unwrap();
    let page = WindowResourcePage { resource, index: 1 };
    assert_eq!(WindowLaneQuote::new("héllo".len(), [resource], 1), Err(WindowResourceRefusal::Capacity));
    assert_eq!(WindowLaneQuote::new(1, [resource], 100), Err(WindowResourceRefusal::Extent));
    let quote = WindowLaneQuote::new("héllo".len(), [resource], 100).unwrap();
    assert_eq!(quote.turn_grant().maximum_capacity_bytes, "héllo".len());
    assert!(quote.turn_grant().maximum_copy_bytes >= WorldResourceTextCursor::birth_copy_bytes());
    let mut lane = WindowLaneResource::new(quote, resource.digest);
    assert_eq!(lane.begin_segment(0, resource, "other", "surface/lane/0"), Err(WindowResourceRefusal::Authority));
    lane.begin_segment(0, resource, "window", "surface/lane/0").unwrap();
    assert_eq!(lane.pending_request(), Some((resource, 1)));
    assert_eq!(lane.pending_action(), Some((0, resource, 1)));
    assert!(lane.acknowledge_action(0, resource, 1, quote.turn_grant()).is_some());
    lane.begin_page(page).unwrap();
    assert_eq!(lane.pending_action(), None);
    assert_eq!(lane.append_demand("hé").unwrap().capacity_bytes, "héllo".len());
    let mut denied = work(0, 100);
    assert!(!lane.append("hé", &mut denied, &mut None).unwrap());
    assert_eq!(denied.receipt(), RetainedCloneProgress::default());
    let mut reserve = RetainedWorkLedger::new(quote.turn_grant());
    assert!(!lane.append("hé", &mut reserve, &mut None).unwrap());
    assert!(reserve.receipt().retained_capacity_bytes >= "hé".len());
    assert_eq!(lane.append_demand("hé").unwrap().copy_bytes, "hé".len());
    assert!(lane.append("hé", &mut RetainedWorkLedger::new(quote.turn_grant()), &mut None).unwrap());
    assert!(lane.append("llo", &mut RetainedWorkLedger::new(quote.turn_grant()), &mut None).unwrap());
    lane.finish_page().unwrap();
    assert_eq!(lane.pending_request(), None);
    assert_eq!(lane.pending_action(), Some((0, resource, 0)));
    assert!(lane.acknowledge_action(0, resource, 0, quote.turn_grant()).is_some());
    assert!(lane.segment_complete());
    assert!(lane.take(RetainedCloneGrant::default()).is_none());
    let mut verified = VerifiedWorldLanes::default();
    let lane_kind = semio_ui_scene::World3dSceneLane::Meshes;
    let progress = verified.store(7, ui_contract::UiNodeId(1), "surface", lane_kind, &mut lane, quote.turn_grant()).unwrap();
    assert!(verified.matches_kind(semio_ui_scene::SceneResourceKind::World3d));
    assert!(!verified.matches_kind(semio_ui_scene::SceneResourceKind::Canvas2d));
    let source = verified.get_mut(lane_kind).unwrap().owner.take_original().unwrap();
    assert_eq!(source, "héllo");
    assert!(progress.copied_bytes >= std::mem::size_of::<String>());
}

#[test]
fn segments_require_order_and_clearing_before_handoff() {
    let first = WindowResource::new("window", "surface/lane/0", "a").unwrap();
    let second = WindowResource::new("window", "surface/lane/1", "b").unwrap();
    let hash = WindowResource::new("window", "whole", "ab").unwrap().digest;
    let quote = WindowLaneQuote::new(2, [first, second], 2).unwrap();
    let mut lane = WindowLaneResource::new(quote, hash);
    assert_eq!(lane.begin_segment(1, second, "window", "surface/lane/1"), Err(WindowResourceRefusal::Sequence));
    lane.begin_segment(0, first, "window", "surface/lane/0").unwrap();
    assert_eq!(lane.with_segment_owner(|window, owner| window == "window" && owner == "surface/lane/0"), Some(true));
    assert!(lane.acknowledge_action(0, first, 1, quote.turn_grant()).is_some());
    assert_eq!(lane.forced_clear_action(), Some((0, first, 0)));
    lane.begin_page(WindowResourcePage { resource: first, index: 1 }).unwrap();
    assert!(!lane.append("a", &mut RetainedWorkLedger::new(quote.turn_grant()), &mut None).unwrap());
    assert!(lane.append("a", &mut RetainedWorkLedger::new(quote.turn_grant()), &mut None).unwrap());
    lane.finish_page().unwrap();
    assert_eq!(lane.begin_segment(1, second, "window", "surface/lane/1"), Err(WindowResourceRefusal::Sequence));
    assert!(lane.acknowledge_action(0, first, 0, quote.turn_grant()).is_some());
    lane.begin_segment(1, second, "window", "surface/lane/1").unwrap();
    lane.begin_page(WindowResourcePage { resource: second, index: 1 }).unwrap();
    assert!(lane.append("b", &mut RetainedWorkLedger::new(quote.turn_grant()), &mut None).unwrap());
    lane.finish_page().unwrap();
    let (source, _) = lane.take(quote.turn_grant()).unwrap();
    assert_eq!(source, "ab");
}

#[test]
fn scene_carrier_keys_are_bound_to_their_surface_kind() {
    let canvas = semio_ui_scene::Canvas2dSceneLane::Layers.body_key();
    let world = semio_ui_scene::World3dSceneLane::Meshes.body_key();
    assert!(is_scene_resource_lane_key(canvas));
    assert!(is_scene_resource_lane_key(world));
    assert!(scene_lane_matches_surface(canvas, ui_contract::SurfaceKind::Canvas2d));
    assert!(scene_lane_matches_surface(world, ui_contract::SurfaceKind::World3d));
    assert!(!scene_lane_matches_surface(canvas, ui_contract::SurfaceKind::World3d));
    assert!(!scene_lane_matches_surface(world, ui_contract::SurfaceKind::Canvas2d));
    assert!(!is_scene_resource_lane_key("framework.resource.v1.0000000000000001.0000000000000002.1.1"));
}
