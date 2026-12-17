extern crate self as semio_renderer_wgpu_contracts;
extern crate self as semio_renderer_wgpu_scene_state;
extern crate self as semio_ui_wgpu_hosting;

pub mod canvas_mounted_source_acquire {
    #[derive(Clone, Copy)]
    pub struct CanvasMountedSourceClaim{
        pub node:usize,pub document:u64,pub window_generation:u64,pub document_generation:u64,
        pub component_generation:u64,pub content_revision:u64,
    }
}
pub mod scene_slots{
    use super::*;
    pub enum SlotContent<'a>{Scene(&'a UiComponentSceneNode),Image}
    pub struct SceneSlot<'a>{
        pub node:usize,pub document_id:Option<u64>,pub component_generation:u64,
        pub content_revision:u64,pub content:SlotContent<'a>,pub key:&'a tree::NodeKey,
    }
}

#[test]
fn mounted_camera_rejects_rebinding_after_admission(){
    use canvas_mounted_source_acquire::CanvasMountedSourceClaim;
    use pointer_gate::camera::CanvasMountedCameraSource;
    use scene_slots::{SceneSlot,SlotContent};
    REGISTRY.with(|cell|*cell.borrow_mut()=Default::default());
    let mut job=caller();
    let scene=scene();
    let target=owner();
    let key=target.key.clone();
    let claim=CanvasMountedSourceClaim{node:17,document:5,window_generation:3,document_generation:9,component_generation:7,content_revision:10};
    let slot=SceneSlot{node:17,document_id:Some(5),component_generation:7,content_revision:10,content:SlotContent::Scene(&scene),key:&key};
    let source=CanvasMountedCameraSource{claim,slot:&slot,window_id:"edit",window_generation:3,document_generation:9};
    let bounds=Rect{w:120.0,h:120.0};
    let mut target=Some(target);
    let same_copy=RetainedCloneGrant{maximum_copy_bytes:0,..TURN};
    let (begin,receipt,_,work)=original(&mut job,same_copy,|effect|source.begin_original(&mut target,bounds,effect));
    assert!(matches!(begin,CanvasScenePrepareBegin::Pending));
    assert_eq!((receipt,work),(Default::default(),0));
    assert!(target.is_some());
    let (begin,_,_,_)=original(&mut job,TURN,|effect|source.begin_original(&mut target,bounds,effect));
    let CanvasScenePrepareBegin::Preparing(mut camera)=begin else {panic!("mounted camera failed admission")};
    assert!(target.is_none());
    let replacement=SceneSlot{content_revision:11,key:&key,node:17,document_id:Some(5),component_generation:7,content:SlotContent::Scene(&scene)};
    let rebound=CanvasMountedCameraSource{
        claim:CanvasMountedSourceClaim{content_revision:11,..claim},slot:&replacement,
        window_id:"edit",window_generation:3,document_generation:9,
    };
    let (state,receipt,actual,work)=original(&mut job,TURN,|effect|rebound.step_original(&mut camera,effect));
    assert_eq!((state,receipt,actual,work),(CanvasScenePrepareStep::Stale,Default::default(),None,0));
    for _ in 0..16 {
        let (state,_,_,_)=original(&mut job,TURN,|effect|source.step_original(&mut camera,effect));
        if state==CanvasScenePrepareStep::Ready {break;}
    }
    let (stale,_,_,_)=original(&mut job,TURN,|effect|{
        let result=rebound.take_ready_original(&mut camera,effect);
        assert!(result.is_err());
        Ok((true,Default::default()))
    });
    assert!(stale);
    let (mut update,_,_,_)=original(&mut job,TURN,|effect|Ok(source.take_ready_original(&mut camera,effect)?.unwrap()));
    assert_eq!(update.viewport.zoom,2.0);
    assert_eq!(update.revision,Some(19));
    REGISTRY.with(|cell|assert_eq!(cell.borrow().len(),0));
    retire_mount(&mut job,&mut update);
    job.retire(STOCK);
}
