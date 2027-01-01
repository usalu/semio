//! 🧪️ A paid PNG scan reaches and retires its exact instance session.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_plugin::ArtifactInstanceOperationOwnerAliasRetirement;
use semio_plugin::plugin_app_close_prelude::PublishedAccess;
use semio_s_artifact_raster_raster_model::{retire_raster_value_cold, semio_image_from_rgba8};
use std::sync::Arc;

#[test]
fn png_scan_is_delivered_to_same_instance_and_retires() {
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let owner = ArtifactInstanceOperationOwnerHandle::new(Box::new(semio_plugin::app::EmptyArtifactInstanceOperationOwner));
    let mut pixels = vec![0; 32 * 32 * 4];
    pixels[..4].copy_from_slice(&[235, 45, 19, 255]);
    let image = Arc::new(semio_image_from_rgba8(32, 32, pixels));
    let payload = RasterImagePayload::from_shared(image.clone(), grant).result.ok().unwrap().0;
    let version = RasterThumbnailVersion { generation: 17, canonical_revision: [3; 32] };
    let mut preview = PngPreview::default();
    let short = semio_framework_value::RetainedCloneGrant { maximum_items: 0, ..grant };
    assert!(!caller.turn(short, |cx| preview.step(&owner, 991, "asset", &payload, version, cx)).unwrap());
    let mut done = false;
    for _ in 0..100_000 {
        if caller.turn(grant, |cx| preview.step(&owner, 991, "asset", &payload, version, cx)).unwrap() { done = true; break; }
    }
    assert!(done);
    let mut settled = false;
    for _ in 0..10000 {
        if caller.turn(grant, |cx| settle(&owner, 991, 4, &[5; 32], Some(7), false, cx)).unwrap() { settled = true; break; }
    }
    assert!(settled);
    let visible = caller.turn(grant, |cx| owner.with_published_inference(SLOT, NAME, false, cx, |session: &mut RasterThumbnailSession, _| Ok(session.read("asset", 4, &[5; 32], 7, image.as_ref()).is_some_and(|cells| cells[0] == [235, 45, 19, 64])))) .unwrap();
    assert!(matches!(visible, PublishedAccess::Applied(true)));
    let uri = caller.turn(grant, |cx| owner.with_published_inference(SLOT, NAME, false, cx, |session: &mut RasterThumbnailSession, _| Ok(session.read_uri("asset", 4, &[5; 32], 7, image.as_ref()).is_some()))).unwrap();
    assert!(matches!(uri, PublishedAccess::Applied(true)));
    let stale = caller.turn(grant, |cx| owner.with_published_inference(SLOT, NAME, false, cx, |session: &mut RasterThumbnailSession, _| Ok(session.read("asset", 4, &[5; 32], 8, image.as_ref()).is_some()))) .unwrap();
    assert!(matches!(stale, PublishedAccess::Applied(false)));
    assert_eq!(caller.turn(grant, |cx| prepare_candidate(&owner, "asset", image.as_ref(), 4, &[5; 32], 7, cx)).unwrap(), ReplacementState::Current);
    let short_copy = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    assert_eq!(caller.turn(short_copy, |cx| prepare_candidate(&owner, "other", image.as_ref(), 4, &[5; 32], 7, cx)).unwrap(), ReplacementState::Pending);
    let mut vacant = false;
    for _ in 0..10000 {
        if caller.turn(grant, |cx| prepare_candidate(&owner, "other", image.as_ref(), 4, &[5; 32], 7, cx)).unwrap() == ReplacementState::Vacant { vacant = true; break; }
    }
    assert!(vacant);
    for _ in 0..10000 { if preview.terminal_is_empty() { break; } caller.turn(grant, |cx| preview.close_step(cx).map(|_| ())).unwrap(); }
    assert!(preview.terminal_is_empty());
    retire_raster_value_cold(payload).unwrap();
    let mut aliases = ArtifactInstanceOperationOwnerAliasRetirement::new(owner);
    for _ in 0..10000 { if aliases.terminal_is_empty() { break; } caller.turn(grant, |cx| aliases.step(cx, grant).map(|_| ()).map_err(Into::into)).unwrap(); }
    assert!(aliases.terminal_is_empty());
    caller.finish();
    canceled_scan_retires_its_original_session_before_return();
}

fn canceled_scan_retires_its_original_session_before_return() {
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let owner = ArtifactInstanceOperationOwnerHandle::new(Box::new(semio_plugin::app::EmptyArtifactInstanceOperationOwner));
    let image = Arc::new(semio_image_from_rgba8(512, 512, vec![0; 512 * 512 * 4]));
    let payload = RasterImagePayload::from_shared(image.clone(), grant).result.ok().unwrap().0;
    let version = RasterThumbnailVersion { generation: 17, canonical_revision: [3; 32] };
    let mut preview = PngPreview::default();
    for _ in 0..10000 {
        if preview.state.original().is_some_and(|state| state.phase == 5) { break; }
        assert!(!caller.turn(grant, |cx| preview.step(&owner, 991, "asset", &payload, version, cx)).unwrap());
    }
    assert!(preview.state.original().is_some_and(|state| state.phase == 5));
    let short = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: RasterThumbnailWork::advance_demands().copy_bytes - 1, ..grant };
    assert!(!caller.turn(short, |cx| preview.step(&owner, 991, "asset", &payload, version, cx)).unwrap());
    let progress = caller.turn(grant, |cx| owner.with_published_inference(SLOT, NAME, false, cx, |session: &mut RasterThumbnailSession, _| Ok(session.progress(991)))).unwrap();
    assert!(matches!(progress, PublishedAccess::Applied(Some(0))));
    assert!(!caller.work_turn(grant, 512, |cx| preview.step(&owner, 991, "asset", &payload, version, cx)).unwrap());
    assert!(!caller.turn(grant, |cx| preview.step(&owner, 991, "wrong", &payload, version, cx)).unwrap());
    assert!(preview.state.original().is_some_and(|state| state.phase == 8));
    let mut settled = false;
    for _ in 0..10000 {
        if caller.turn(grant, |cx| settle(&owner, 991, 17, &[3; 32], None, true, cx)).unwrap() { settled = true; break; }
    }
    assert!(settled);
    let visible = caller.turn(grant, |cx| owner.with_published_inference(SLOT, NAME, false, cx, |session: &mut RasterThumbnailSession, _| Ok(session.read("asset", 4, &[5; 32], 7, image.as_ref()).is_some()))).unwrap();
    assert!(matches!(visible, PublishedAccess::Applied(false)));
    for _ in 0..10000 { if preview.terminal_is_empty() { break; } caller.turn(grant, |cx| preview.close_step(cx).map(|_| ())).unwrap(); }
    assert!(preview.terminal_is_empty());
    retire_raster_value_cold(payload).unwrap();
    let mut aliases = ArtifactInstanceOperationOwnerAliasRetirement::new(owner);
    for _ in 0..10000 { if aliases.terminal_is_empty() { break; } caller.turn(grant, |cx| aliases.step(cx, grant).map(|_| ()).map_err(Into::into)).unwrap(); }
    assert!(aliases.terminal_is_empty());
    caller.finish();
}
