
#[test]
fn owns_pointer_then_camera_until_funded_scene_handoff_or_cancel(){
    use canvas_mounted_source_acquire::CanvasMountedSourceClaim;
    use canvas_mounted_source_acquire::pointer::camera::CanvasMountedCameraSource;
    use handoff::scene_prepare::{CanvasMountedScenePrepare,CanvasMountedScenePrepareStep as Phase};
    use scene_slots::{SceneSlot,SlotContent};
    for finish in [false,true] {
        REGISTRY.with(|cell|*cell.borrow_mut()=Default::default());
        let mut job=caller();
        let scene=scene();
        let key=owner().key;
        let claim=CanvasMountedSourceClaim{node:17,document:5,window_generation:3,document_generation:9,component_generation:7,content_revision:10};
        let slot=SceneSlot{node:17,document_id:Some(5),component_generation:7,content_revision:10,content:SlotContent::Scene(&scene),key:&key};
        let source=||CanvasMountedCameraSource{claim,slot:&slot,window_id:"edit",window_generation:3,document_generation:9};
        let bounds=Rect{w:120.0,h:120.0};
        let mut prep=CanvasMountedScenePrepare::default();
        let mut update=None;
        let mut hit=None;
        let denied=RetainedCloneGrant{maximum_capacity_bytes:0,..TURN};
        assert_eq!(job.turn(denied,|cx|prep.advance_original_step(source(),bounds,&mut update,&mut hit,cx)).unwrap(),(Phase::Pending,false));
        let actions=if finish {32}else{9};
        for _ in 0..actions {
            let (phase,_)=job.turn(TURN,|cx|prep.advance_original_step(source(),bounds,&mut update,&mut hit,cx)).unwrap();
            assert!(matches!(phase,Phase::Pending|Phase::Ready));
            if phase==Phase::Ready{break;}
        }
        if finish {
            let mut update=update.take().unwrap();
            assert_eq!(update.viewport.zoom,2.0);
            assert_eq!(hit.as_deref(),Some("canvas"));
            assert!(prep.terminal_is_empty());
            retire_mount(&mut job,&mut update);
        } else {
            assert!(update.is_none()&&!prep.terminal_is_empty());
        }
        for _ in 0..64 {
            if job.turn(TURN,|cx|prep.close_original_step(&mut hit,cx)).unwrap().0 {break;}
        }
        assert!(prep.terminal_is_empty()&&hit.is_none());
        REGISTRY.with(|cell|assert_eq!(cell.borrow().len(),0));
        job.retire(STOCK);
    }
}
