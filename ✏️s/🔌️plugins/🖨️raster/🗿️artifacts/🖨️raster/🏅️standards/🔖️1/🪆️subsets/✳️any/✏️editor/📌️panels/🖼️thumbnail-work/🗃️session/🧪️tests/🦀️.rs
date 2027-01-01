//! 🧪️ Exact session identity and retained scan custody laws.
use super::*;
use semio_s_artifact_raster_raster_model::{retire_raster_value_cold, semio_image_from_rgba8};
use std::sync::Arc;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: 64 }
}

#[test]
fn scan_seals_only_the_matching_incarnation_and_retires_stale_work() {
    let image = Arc::new(semio_image_from_rgba8(32, 32, vec![0; 32 * 32 * 4]));
    let other = Arc::new(semio_image_from_rgba8(1, 1, vec![0; 4]));
    let version = RasterThumbnailVersion { generation: 2, canonical_revision: [3; 32] };
    let alias = || RasterImagePayload::from_shared(image.clone(), grant()).result.ok().unwrap().0;
    let mut session = RasterThumbnailSession::default();
    let (work, _) = RasterThumbnailWork::admit(alias(), version, grant()).result.ok().unwrap();
    let short = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant() };
    let work = session.start(9, "asset", work, short).result.err().unwrap();
    let work = session.start(9, &"x".repeat(MAX_KEY_BYTES + 1), work, grant()).result.err().unwrap();
    assert!(session.start(9, "asset", work, grant()).result.is_ok());
    assert_eq!(session.advance(8, 1), 0);
    assert!(!session.matches_source(9, "asset", version, other.as_ref()));
    assert!(!session.matches_source(9, "wrong", version, image.as_ref()));
    while !session.is_complete(9) { assert!(session.advance(9, 17) > 0); }
    assert!(session.complete(9, version, image.as_ref(), short).result.is_err());
    assert!(session.complete(9, version, image.as_ref(), grant()).result.ok().unwrap().0);
    assert_eq!(session.commit(9, 4, [5; 32], 7, false, grant()).result.ok().unwrap().0, SessionStep::Acknowledged);
    for row in include_str!("🔣️.csv").lines().skip(1) {
        let fields = row.split(',').collect::<Vec<_>>();
        let generation = fields[1].parse().unwrap();
        let revision = [fields[2].parse().unwrap(); 32];
        let incarnation = fields[3].parse().unwrap();
        let source = if fields[4] == "true" { image.as_ref() } else { other.as_ref() };
        assert_eq!(session.read(fields[0], generation, &revision, incarnation, source).is_some(), fields[5] == "true");
    }
    assert!(session.project("asset", 4, &[5; 32], 7, image.as_ref(), short).result.is_err());
    assert!(session.project("asset", 4, &[5; 32], 8, image.as_ref(), grant()).result.ok().unwrap().is_none());
    assert!(session.project("asset", 4, &[5; 32], 7, other.as_ref(), grant()).result.ok().unwrap().is_none());
    let (projection, receipt) = session.project("asset", 4, &[5; 32], 7, image.as_ref(), grant()).result.ok().unwrap().unwrap();
    assert_eq!(receipt.copied_bytes, RasterThumbnailSession::projection_demands().copy_bytes);
    assert!(projection.cells_for("asset").is_some());
    assert!(projection.cells_for("wrong").is_none());
    assert_eq!(session.commit(9, 2, [3; 32], 7, true, grant()).result.ok().unwrap().0, SessionStep::Acknowledged);
    assert_eq!(session.begin_replacement(4, &[5; 32], 7, grant()).result.ok().unwrap().0, SessionStep::Noop);
    assert!(session.begin_replacement(4, &[5; 32], 8, short).result.is_err());
    assert!(session.read("asset", 4, &[5; 32], 7, image.as_ref()).is_some());
    assert_eq!(session.begin_candidate_replacement("asset", 4, &[5; 32], 7, image.as_ref(), grant()).result.ok().unwrap().0, SessionStep::Noop);
    assert!(session.begin_candidate_replacement("other", 4, &[5; 32], 7, image.as_ref(), short).result.is_err());
    assert_eq!(session.begin_candidate_replacement("other", 4, &[5; 32], 7, image.as_ref(), grant()).result.ok().unwrap().0, SessionStep::CleanupPending);
    assert!(session.read("asset", 4, &[5; 32], 7, image.as_ref()).is_none());
    assert!(session.cleanup_owner_mut().is_some());
    retire_raster_value_cold(session).unwrap();
    let mut canceled = RasterThumbnailSession::default();
    let (work, _) = RasterThumbnailWork::admit(alias(), version, grant()).result.ok().unwrap();
    assert!(canceled.start(10, "asset", work, grant()).result.is_ok());
    assert_eq!(canceled.advance(10, 1), 1);
    assert_eq!(canceled.commit(10, 2, [3; 32], 7, true, grant()).result.ok().unwrap().0, SessionStep::CleanupPending);
    assert!(canceled.work_cleanup_owner_mut().is_some());
    retire_raster_value_cold(canceled).unwrap();
}


#[test]
fn uri_transfer_is_source_bound_incremental_and_incarnation_checked() {
    use semio_framework_ui_row_thumbnail::IndexedWork;
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    let image = Arc::new(semio_image_from_rgba8(1, 1, vec![235, 45, 19, 64]));
    let version = RasterThumbnailVersion { generation: 2, canonical_revision: [3; 32] };
    let alias = RasterImagePayload::from_shared(image.clone(), grant()).result.ok().unwrap().0;
    let (scan, _) = RasterThumbnailWork::admit(alias, version, grant()).result.ok().unwrap();
    let mut session = RasterThumbnailSession::default();
    assert!(session.start(9, "asset", scan, grant()).result.is_ok());
    while !session.is_complete(9) { assert!(session.advance(9, 17) > 0); }
    assert!(session.complete(9, version, image.as_ref(), grant()).result.ok().unwrap().0);
    let mut encoder = IndexedWork::default();
    for _ in 0..1_000_000 {
        if encoder.result().is_some() { break; }
        let cells = session.encoding_cells(9, "asset", version, image.as_ref()).unwrap();
        assert_eq!(encoder.advance(cells, 1), 1);
    }
    assert!(encoder.result().is_some());
    let short = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant() };
    assert!(session.transfer_uri(9, "asset", version, image.as_ref(), &encoder, short).result.is_err());
    assert!(session.transfer_uri(9, "wrong", version, image.as_ref(), &encoder, grant()).result.ok().unwrap().is_none());
    for _ in 0..1000 {
        let (done, _) = session.transfer_uri(9, "asset", version, image.as_ref(), &encoder, grant()).result.ok().unwrap().unwrap();
        if done { break; }
    }
    assert_eq!(session.commit(9, 4, [5; 32], 7, false, grant()).result.ok().unwrap().0, SessionStep::Acknowledged);
    assert_eq!(session.read_uri("asset", 4, &[5; 32], 7, image.as_ref()).unwrap().as_str(), encoder.result().unwrap());
    assert!(session.read_uri("asset", 4, &[5; 32], 8, image.as_ref()).is_none());
    let mut owner = ControlledRetirement::retain((session, encoder));
    let mut caller = OriginalWorkFixture::new();
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        caller.turn(grant(), |cx| {
            let demand = owner.selected_demand(1024)?;
            semio_plugin::__job::close_original_effect_step(cx, demand, |effect| owner.step(1024, effect))?;
            Ok(())
        }).unwrap();
    }
    assert!(owner.terminal_is_empty());
    caller.finish();
}
