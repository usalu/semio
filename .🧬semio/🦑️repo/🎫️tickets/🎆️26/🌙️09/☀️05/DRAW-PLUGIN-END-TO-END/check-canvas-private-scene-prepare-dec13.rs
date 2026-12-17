
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant, RetainedCloneProgress, receive_original_retained_work};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneStep, RetainedWorkOutcome, ValueError};
use ui::UiComponentSceneNode;
use geometry::Rect;

const STOCK:RetainedCloneGrant=RetainedCloneGrant { maximum_items:65536,maximum_copy_bytes:1<<24,
    maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128 };
const TURN:RetainedCloneGrant=RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:8192,
    maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:8 };

fn caller()->OriginalJobFixtureCaller {
    OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<20)
}

fn original<T>(caller:&mut OriginalJobFixtureCaller, grant:RetainedCloneGrant,
    run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<(T,RetainedCloneProgress),ValueError>)
    -> (T,RetainedCloneProgress,Option<usize>,u128)
{
    caller.turn(grant,|cx| {
        let ((result,actual),work)=cx.with_original_effect(grant,|_,effect| {
            let result=run(effect);
            (result,*effect.actual())
        })?.unwrap();
        let (output,progress)=result?;
        receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome {
            result:Ok(RetainedCloneStep::Progress(progress)),work })?;
        Ok((output,progress,actual,work))
    }).unwrap()
}

fn owner()->ScenePointerTarget {
    ScenePointerTarget { document_id:5,host_id:"canvas".into(),window_id:"edit".into(),surface_id:"surface".into(),
        window_generation:3,component_generation:7,kind:SurfaceKind::Canvas2d,node:17,key:tree::NodeKey::Explicit("drawing".into()) }
}

fn scene()->UiComponentSceneNode {
    UiComponentSceneNode { host_id:"canvas".into(),surface_id:"surface".into(),controller_id:"camera".into(),
        component_kind:SurfaceKind::Canvas2d,canvas_2d:Some(ui::Canvas {
            camera_x:91.0,camera_y:94.0,zoom:1.0,
            framing:Some(framing::Canvas2dFraming { revision:19,bounds:[10.0,20.0,40.0,70.0],padding:10.0 }),
        }) }
}

fn by_original(job:&mut OriginalJobFixtureCaller, scene:&UiComponentSceneNode) -> CanvasSceneUpdatePrepare {
    let mut slot=Some(owner());
    let bounds=Rect { w:120.0,h:120.0 };
    let (begin,_,_,_)=original(job,TURN,|effect|CanvasSceneUpdatePrepare::begin_original(&mut slot,scene,bounds,effect));
    assert!(slot.is_none());
    match begin { CanvasScenePrepareBegin::Preparing(build) => build, _=>panic!("expected private mount") }
}

fn retire_mount(job:&mut OriginalJobFixtureCaller, update:&mut CanvasSceneUpdate) {
    for _ in 0..32 {
        if update.next_close_demand().is_none() { return; }
        original(job,TURN,|effect| {
            assert!(effect.performed(1)?);
            Ok(((),update.close_step(effect.grant()).unwrap()))
        });
    }
    panic!("mount update retirement incomplete");
}

#[test]
fn private_camera_and_mount_publish_only_after_platform_acceptance() {
    REGISTRY.with(|cell|*cell.borrow_mut()=Default::default());
    let mut job=caller();
    let scene=scene();
    let mut build=by_original(&mut job,&scene);
    let no_capacity=RetainedCloneGrant { maximum_capacity_bytes:0,..TURN };
    let (state,progress,actual,work)=original(&mut job,no_capacity,|effect|build.step_original(&scene,effect));
    assert_eq!((state,progress,actual,work),(CanvasScenePrepareStep::Pending,Default::default(),None,0));
    let mut ready=false;
    let mut allocations=0;
    for _ in 0..16 {
        let (state,progress,actual,work)=original(&mut job,TURN,|effect|build.step_original(&scene,effect));
        if let Some(capacity)=actual {
            assert_eq!(capacity,progress.retained_capacity_bytes);
            assert_eq!(work,1+capacity as u128);
            allocations+=1;
        }
        REGISTRY.with(|cell|assert_eq!(cell.borrow().len(),0));
        if state==CanvasScenePrepareStep::Ready { ready=true;break; }
    }
    assert!(ready);
    assert_eq!(allocations,10);
    let (mut update,_,_,_)=original(&mut job,TURN,|effect|Ok(build.take_ready_original(effect)?.unwrap()));
    assert_eq!(update.revision,Some(19));
    assert_eq!(update.controller.as_deref(),Some("camera"));
    let mount=update.new_mount.as_ref().unwrap();
    assert_eq!(mount.key,"canvas");
    assert_eq!(mount.mount.as_ref(),Some(&update.owner));
    assert_eq!(mount.camera.as_ref(),Some(&update.owner));
    assert_eq!((update.viewport.x,update.viewport.y,update.viewport.zoom),(25.0,45.0,2.0));
    println!("CAMERA {} {} {}",update.viewport.x,update.viewport.y,update.viewport.zoom);
    {
        let mut batch=CanvasSceneUpdates::default();
        batch.push(&mut update).unwrap();
        assert_eq!(accept_canvas_scene_frame(&mut batch,8.0,||Err("surface denied")),CanvasSceneAcceptance::Surface("surface denied"));
        REGISTRY.with(|cell|assert_eq!(cell.borrow().len(),0));
        assert_eq!(accept_canvas_scene_frame(&mut batch,8.0,||Ok::<(),()>(())),CanvasSceneAcceptance::Accepted);
    }
    REGISTRY.with(|cell| {
        let state=cell.borrow();
        let state=state.get("canvas").unwrap();
        assert_eq!(state.canvas_framing_revision,Some(19));
        assert_eq!(state.pending_canvas_camera_deadline,Some(128.0));
        assert_eq!(state.camera_dispatch_controller_id.as_deref(),Some("camera"));
    });
    let mut repeat=by_original(&mut job,&scene);
    let (state,_,_,work)=original(&mut job,TURN,|effect|repeat.step_original(&scene,effect));
    assert_eq!((state,work),(CanvasScenePrepareStep::Ready,0));
    let (mut second,_,_,_)=original(&mut job,TURN,|effect|Ok(repeat.take_ready_original(effect)?.unwrap()));
    assert!(second.controller.is_none());
    assert!(second.new_mount.is_none());
    retire_mount(&mut job,&mut update);
    retire_mount(&mut job,&mut second);
    job.retire(STOCK);
}

#[test]
fn stale_input_and_partial_cancel_keep_mount_private() {
    REGISTRY.with(|cell|*cell.borrow_mut()=Default::default());
    let mut job=caller();
    let scene=scene();
    let mut build=by_original(&mut job,&scene);
    let mut allocated=0;
    for _ in 0..4 {
        let (_,receipt,_,_)=original(&mut job,TURN,|effect|build.step_original(&scene,effect));
        allocated+=receipt.retained_capacity_bytes;
    }
    assert!(allocated>0);
    let mut replacement=scene.clone();
    replacement.controller_id="different-camera".into();
    let (state,receipt,actual,work)=original(&mut job,TURN,|effect|build.step_original(&replacement,effect));
    assert_eq!((state,receipt,actual,work),(CanvasScenePrepareStep::Stale,Default::default(),None,0));
    original(&mut job,TURN,|effect|build.close_original(effect));
    let no_release=RetainedCloneGrant { maximum_release_bytes:0,..TURN };
    let (closed,receipt,_,work)=original(&mut job,no_release,|effect|build.close_original(effect));
    assert_eq!((closed,receipt,work),(false,Default::default(),0));
    let mut released=0;
    let mut closed=false;
    for _ in 0..32 {
        let (done,receipt,_,_)=original(&mut job,TURN,|effect|build.close_original(effect));
        released+=receipt.released_bytes;
        if done {closed=true;break;}
    }
    assert!(closed);
    assert!(released>allocated);
    REGISTRY.with(|cell|assert_eq!(cell.borrow().len(),0));
    job.retire(STOCK);
}
