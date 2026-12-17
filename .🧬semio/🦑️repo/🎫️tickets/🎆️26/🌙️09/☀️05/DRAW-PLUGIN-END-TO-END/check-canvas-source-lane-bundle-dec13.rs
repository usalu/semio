#[test]
fn ready_bundle_requires_the_same_revision_and_a_whole_transfer_grant() {
    let scene = Component {
        component_kind: ui::SurfaceKind::Canvas2d,
        canvas_2d: Some(Canvas2dScene {
            layers_json: BASE.to_string(),
            overlay_layers_json: Some(OVERLAY.to_string()),
            raster_sources_json: Some(RASTER.to_string()),
        }),
    };
    let mut job = caller();
    let mut owner = start(&mut job, &scene, 1);
    let bytes = std::mem::size_of::<[Option<String>; 3]>() + std::mem::size_of::<acquire::CanvasMountedSourceBundle>();
    for _ in 0..10_000 {
        if step(&mut job, &mut owner, &scene, 1) == S::Ready { break; }
    }
    assert!(owner.ready_claim().is_some());
    let short = RetainedCloneGrant { maximum_copy_bytes: bytes - 1, ..STOCK };
    job.turn(short, |cx| {
        let (result, work) = cx.with_original_effect(short, |_, e| owner.take_bundle_original(&slot(&scene, 1), 6, 7, e))?.unwrap();
        assert!(result?.is_none());
        assert_eq!(work, 0);
        Ok(())
    }).unwrap();
    job.turn(STOCK, |cx| {
        let (result, work) = cx.with_original_effect(STOCK, |_, e| owner.take_bundle_original(&slot(&scene, 2), 6, 7, e))?.unwrap();
        assert!(result.is_err());
        assert_eq!(work, 0);
        Ok(())
    }).unwrap();
    let bundle = job.turn(STOCK, |cx| {
        let (result, work) = cx.with_original_effect(STOCK, |_, e| owner.take_bundle_original(&slot(&scene, 1), 6, 7, e))?.unwrap();
        let (bundle, progress) = result?.unwrap();
        assert_eq!((progress.copied_bytes, work), (bytes, 1));
        receive_original_retained_work::<ValueError>(cx, RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(progress)), work })?;
        Ok(bundle)
    }).unwrap();
    assert_eq!(bundle.claim.content_revision, 1);
    assert_eq!(bundle.claim.document_generation, 7);
    assert_eq!(bundle.base.as_deref(), Some(BASE));
    assert_eq!(bundle.overlay.as_deref(), Some(OVERLAY));
    assert_eq!(bundle.raster.as_deref(), Some(RASTER));
    job.turn(STOCK, |cx| {
        let (result, work) = cx.with_original_effect(STOCK, |_, e| owner.take_bundle_original(&slot(&scene, 1), 6, 7, e))?.unwrap();
        assert!(result?.is_none());
        assert_eq!(work, 0);
        Ok(())
    }).unwrap();
    close(&mut job, &mut owner);
    job.retire(STOCK);
}
