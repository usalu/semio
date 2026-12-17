
use acquire::custody::CanvasMountedSourceCustody;

#[test]
fn acquired_bundle_can_cancel_before_any_sequence_admission(){
    let scene=Component{component_kind:ui::SurfaceKind::Canvas2d,canvas_2d:Some(Canvas2dScene{
        layers_json:BASE.into(),overlay_layers_json:Some(OVERLAY.into()),raster_sources_json:Some(RASTER.into()),
    })};
    let mut job=caller();
    let mut custody=CanvasMountedSourceCustody::default();
    let denied=RetainedCloneGrant{maximum_copy_bytes:0,..STOCK};
    let current=slot(&scene,1);
    let status=job.turn(denied,|cx|custody.advance_original_step(&current,6,7,1<<20,cx)).unwrap();
    assert_eq!(status,(S::Pending,false));
    assert!(custody.terminal_is_empty());
    let mut ready=false;
    for _ in 0..70 {
        let(state,changed)=job.turn(STOCK,|cx|custody.advance_original_step(&current,6,7,1<<20,cx)).unwrap();
        if state==S::Ready {ready=true;break;}
        assert!(changed);
    }
    assert!(ready);
    assert_eq!(custody.ready_claim().unwrap().content_revision,1);
    let bundle=custody.ready_bundle_mut().unwrap().as_ref().unwrap();
    assert_eq!((bundle.base.as_deref(),bundle.overlay.as_deref(),bundle.raster.as_deref()),(Some(BASE),Some(OVERLAY),Some(RASTER)));
    let stale=job.turn(STOCK,|cx|custody.advance_original_step(&slot(&scene,2),6,7,1<<20,cx)).unwrap();
    assert_eq!(stale,(S::Stale,false));
    let zero=RetainedCloneGrant{maximum_release_bytes:0,..STOCK};
    let held=job.turn(zero,|cx|custody.close_original_step(cx)).unwrap();
    assert_eq!(held,(S::Pending,false));
    assert!(custody.ready_bundle_mut().unwrap().as_ref().unwrap().base.is_some());
    for _ in 0..5 {
        let(state,_)=job.turn(STOCK,|cx|custody.close_original_step(cx)).unwrap();
        if state==S::Closed {break;}
    }
    assert!(custody.terminal_is_empty());
    job.retire(STOCK);
}
