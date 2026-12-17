
#[test]
fn mounted_producer_frame_viewports_follow_sealed_payloads() {
    use actual_frame_output::{SceneFrameEffects,SceneFrameOutput,SceneFrameOutputBatch,SceneFrameViewport};
    use viewport_theme::{geometry::Rect as ViewportRect,Level};
    struct Payload;
    impl SceneFrameEffects for Payload {
        fn next_prepare_demand(&self)->RetainedCloneGrant {
            RetainedCloneGrant { maximum_items:2,maximum_copy_bytes:17,maximum_depth:2,..Default::default() }
        }
        fn next_close_demand(&self)->RetainedCloneGrant { Default::default() }
        fn close_step(&mut self,_grant:RetainedCloneGrant)->(bool,RetainedCloneProgress) {
            (true,Default::default())
        }
    }

    let capture=SceneFrameOutput::viewport_capture_demand();
    assert_eq!(capture.maximum_items,1);
    assert_eq!(capture.maximum_copy_bytes,std::mem::size_of::<Option<SceneFrameViewport>>());
    let first=ViewportRect{x:-13.25,y:18.5,w:120.0,h:23.0};
    let second=ViewportRect{x:67.0,y:0.5,..first};
    assert!(SceneFrameViewport::from_paint(ViewportRect{x:f32::NAN,..first},Level::Window).is_none());
    assert!(SceneFrameViewport::from_paint(ViewportRect{w:0.0,..first},Level::Window).is_none());
    assert!(SceneFrameViewport::from_paint(ViewportRect{h:f32::INFINITY,..first},Level::Window).is_none());
    assert!(SceneFrameViewport::from_paint(ViewportRect{x:f32::MAX,w:f32::MAX,..first},Level::Window).is_none());

    let mut batch=SceneFrameOutputBatch::default();
    for (rect,level) in [(first,Level::Window),(second,Level::Pane)] {
        let captured=SceneFrameViewport::from_paint(rect,level).unwrap();
        let mut original=SceneFrameOutput::default();
        assert_eq!(original.painted_prepare_demand(),Some(Default::default()));
        assert!(original.seal_for_paint(captured,capture).is_none());
        assert!(original.install(Box::new(Payload)).is_ok());
        let demand=original.painted_prepare_demand().unwrap();
        assert_eq!(demand.maximum_copy_bytes,capture.maximum_copy_bytes+17);
        let short=RetainedCloneGrant { maximum_copy_bytes:demand.maximum_copy_bytes-1,..demand };
        assert!(original.painted_prepare_grant(short).is_none());
        let child=original.painted_prepare_grant(demand).unwrap();
        assert_eq!(child,original.next_prepare_demand());
        let denied=RetainedCloneGrant { maximum_copy_bytes:capture.maximum_copy_bytes-1,..capture };
        assert!(original.seal_for_paint(captured,denied).is_none());
        assert!(!original.is_sealed());
        let receipt=original.seal_for_paint(captured,capture).unwrap();
        assert_eq!(receipt.copied_items,capture.maximum_items);
        assert_eq!(receipt.copied_bytes,capture.maximum_copy_bytes);
        assert!(original.seal_for_paint(captured,capture).is_none());
        assert!(batch.push_prepared(&mut original));
        assert!(original.is_empty());
    }
    let mut prepared=batch.painted_documents_mut::<Payload>().unwrap();
    let (a,_)=prepared.next().unwrap().unwrap();
    let (b,_)=prepared.next().unwrap().unwrap();
    assert!(prepared.next().is_none());
    assert_eq!(a.rect(),first);
    assert_eq!(b.rect(),second);
    assert_eq!(a.level(),Level::Window);
    assert_eq!(b.level(),Level::Pane);
    assert_ne!(a,b);
    for viewport in [a,b] {
        let rect=viewport.rect();
        let level=match viewport.level() { Level::Window=>1,Level::Pane=>2,_=>unreachable!() };
        println!("Viewport-custody {} {} {} {} {}",rect.x,rect.y,rect.w,rect.h,level);
    }
    drop(prepared);
    assert!(batch.take_prepared::<Payload>(0).is_some());
    assert!(batch.painted_documents_mut::<Payload>().unwrap().next().unwrap().is_none());

    let mut no_viewport=SceneFrameOutput::default();
    assert!(no_viewport.install(Box::new(Payload)).is_ok());
    assert!(no_viewport.seal());
    assert!(batch.push_prepared(&mut no_viewport));
    assert!(batch.painted_documents_mut::<Payload>().unwrap().nth(2).unwrap().is_none());
}
