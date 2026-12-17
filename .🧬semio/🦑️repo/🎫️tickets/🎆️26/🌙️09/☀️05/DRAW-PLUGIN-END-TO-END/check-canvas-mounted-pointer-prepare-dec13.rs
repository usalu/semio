use acquire::{CanvasMountedSourceClaim,CanvasSourceAcquireStep as Step,pointer::CanvasMountedPointerPrepare};
use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller,RetainedCloneGrant,RetainedCloneProgress,receive_original_retained_work};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneStep,RetainedWorkOutcome,ValueError};
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
const CLAIM:CanvasMountedSourceClaim=CanvasMountedSourceClaim{node:NodeId(3),document:UiNodeId(4),component_generation:5,window_generation:6,document_generation:7,content_revision:8};
fn scene()->Component{Component{host_id:"host".into(),surface_id:"surface".into(),canvas_2d:None,component_kind:ui::SurfaceKind::Canvas2d}}
fn slot<'a>(scene:&'a Component,key:&'a tree::NodeKey,revision:u64)->scene_slots::SceneSlot<'a>{scene_slots::SceneSlot{node:CLAIM.node,document_id:Some(CLAIM.document),component_generation:5,content_revision:revision,content:scene_slots::SlotContent::Scene(scene),key}}
fn caller()->OriginalJobFixtureCaller{OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<22)}
fn run<T>(job:&mut OriginalJobFixtureCaller,grant:RetainedCloneGrant,invoke:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<(T,RetainedCloneProgress),ValueError>)->Result<T,ValueError>{
    job.turn(grant, |cx| {
        let(result,work)=cx.with_original_effect(grant,|_,effect|invoke(effect))?.unwrap();
        let(value,progress)=result?;
        receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;
        Ok(value)
    }).map_err(|error| { eprintln!("{error:?}"); ValueError::invariant("native pointer fixture turn refused") })
}
fn begin(job:&mut OriginalJobFixtureCaller,grant:RetainedCloneGrant,slot:&scene_slots::SceneSlot<'_>)->Option<(CanvasMountedPointerPrepare,usize)>{
    run(job,grant,|effect|Ok(match CanvasMountedPointerPrepare::begin_original(CLAIM,slot,"window",6,7,effect)?{
        Some((owner,p))=>(Some((owner,p.retained_capacity_bytes)),p),
        None=>(None,Default::default())
    })).unwrap()
}
fn step(job:&mut OriginalJobFixtureCaller,owner:&mut CanvasMountedPointerPrepare,slot:&scene_slots::SceneSlot<'_>,window:&str)->(Step,usize){
    run(job,STOCK,|effect|{let(s,p)=owner.step_original(slot,window,6,7,effect)?;Ok(((s,p.retained_capacity_bytes),p))}).unwrap()
}
fn close(job:&mut OriginalJobFixtureCaller,owner:&mut CanvasMountedPointerPrepare,grant:RetainedCloneGrant)->(bool,usize){
    run(job,grant,|effect|{let(s,p)=owner.close_original(effect)?;Ok(((s,p.released_bytes),p))}).unwrap()
}
#[test]
fn denial_and_paid_retirement_balance_every_private_string(){
    let scene=scene();
    let key=tree::NodeKey::Explicit("node".into());
    let slot=slot(&scene,&key,8);
    let mut job=caller();
    let short=RetainedCloneGrant{maximum_capacity_bytes:5,..STOCK};
    assert!(begin(&mut job,short,&slot).is_none());
    let(mut owner,mut acquired)=begin(&mut job,STOCK,&slot).unwrap();
    for _ in 0..4 {
        let(state,bytes)=step(&mut job,&mut owner,&slot,"window");
        assert_eq!(state,Step::Pending);
        acquired+=bytes;
    }
    assert_eq!(acquired,25);
    assert_eq!(step(&mut job,&mut owner,&slot,"windox"),(Step::Stale,0));
    assert_eq!(close(&mut job,&mut owner,RetainedCloneGrant{maximum_release_bytes:3,..STOCK}),(false,0));
    let mut released=0;
    for _ in 0..6 {
        let(done,bytes)=close(&mut job,&mut owner,STOCK);
        released+=bytes;
        if done{break}
    }
    assert_eq!(released,acquired);
    assert_eq!(close(&mut job,&mut owner,STOCK),(true,0));
    job.retire(STOCK);
}
#[test]
fn rechecks_same_length_key_and_restores_owner_after_turn_denial(){
    let scene=scene();
    let key=tree::NodeKey::Explicit("node".into());
    let replacement=tree::NodeKey::Explicit("nope".into());
    let mounted=slot(&scene,&key,8);
    let mut job=caller();
    let(mut owner,_)=begin(&mut job,STOCK,&mounted).unwrap();
    assert_eq!(step(&mut job,&mut owner,&slot(&scene,&key,9),"window"),(Step::Stale,0));
    for _ in 0..4 {step(&mut job,&mut owner,&mounted,"window");}
    assert_eq!(step(&mut job,&mut owner,&mounted,"window"),(Step::Ready,0));
    let stale=run(&mut job,STOCK,|effect|Ok((owner.take_ready_original(&slot(&scene,&replacement,8),"window",6,7,effect)?,Default::default())));
    assert!(stale.is_err());
    let short=RetainedCloneGrant{maximum_copy_bytes:0,..STOCK};
    let denied=run(&mut job,short,|effect|Ok((owner.take_ready_original(&mounted,"window",6,7,effect)?,Default::default()))).unwrap();
    assert!(denied.is_none());
    let(target,hit)=run(&mut job,STOCK,|effect|{let(output,p)=owner.take_ready_original(&mounted,"window",6,7,effect)?.unwrap();Ok((output,p))}).unwrap();
    assert_eq!((target.host_id.as_str(),target.window_id.as_str(),target.surface_id.as_str(),hit.as_str()),("host","window","surface","host"));
    assert_eq!(target.key,key);
    assert_eq!(close(&mut job,&mut owner,STOCK),(true,0));
    job.retire(STOCK);
}

#[cfg(mounted_pointer_retirement)]
#[test]
fn closing_taken_parts_is_independent_of_camera_ownership(){
    use acquire::pointer::close_canvas_pointer_parts_original;
    let scene=scene();
    let key=tree::NodeKey::Explicit("node".into());
    let mounted=slot(&scene,&key,8);
    let mut job=caller();
    for camera_took_pointer in [false,true] {
        let(mut builder,mut kept)=begin(&mut job,STOCK,&mounted).unwrap();
        for _ in 0..4 {kept+=step(&mut job,&mut builder,&mounted,"window").1;}
        let (target, hit)=run(&mut job,STOCK,|effect|{
            let (output,progress)=builder.take_ready_original(&mounted,"window",6,7,effect)?.unwrap();
            Ok((output,progress))
        }).unwrap();
        let pointer_bytes=target.host_id.capacity()+target.window_id.capacity()+target.surface_id.capacity()+4;
        let mut target=Some(target);
        let mut hit=Some(hit);
        let mut camera_owner=if camera_took_pointer{target.take()}else{None};
        let short=RetainedCloneGrant{maximum_release_bytes:3,..STOCK};
        let mut close=|job:&mut OriginalJobFixtureCaller, grant|run(job,grant,|effect|{
            let (done, progress)=close_canvas_pointer_parts_original(&mut target,&mut hit,effect)?;
            Ok(((done,progress.released_bytes),progress))
        }).unwrap();
        assert_eq!(close(&mut job,short),(false,0));
        let mut released=0;
        for _ in 0..7 {
            let (done,bytes)=close(&mut job,STOCK);
            released+=bytes;
            if done {break}
        }
        assert_eq!(close(&mut job,STOCK),(true,0));
        assert!(target.is_none()&&hit.is_none());
        assert_eq!(released,kept-if camera_took_pointer{pointer_bytes}else{0});
        if camera_took_pointer {
            let mut left=0;
            while camera_owner.is_some() {
                left+=run(&mut job,STOCK,|effect|{
                    let (_,progress)=close_canvas_pointer_parts_original(&mut camera_owner,&mut None,effect)?;
                    Ok((progress.released_bytes,progress))
                }).unwrap();
            }
            assert_eq!(left,pointer_bytes);
        }
    }
    job.retire(STOCK);
}
