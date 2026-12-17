
fn install_turn(
    caller: &mut semio_framework_job::OriginalJobFixtureCaller,
    grant: RetainedCloneGrant,
    output: &mut SceneFrameOutput,
    spare: &mut Option<Box<CanvasMountedFrameEffects>>,
    incoming: &mut Option<Box<dyn CanvasMountedPayload>>,
    slot: &SceneSlot<'_>,
    generation: u64,
) -> (CanvasMountedInstallStep, u128) {
    use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, ValueError};
    let (step,work)=caller.turn(grant, |cx| {
        let Some((result,work)) = cx.with_original_effect(grant, |_, effect|
            install_mounted_canvas_payload(output,spare,incoming,slot,"window",generation,effect))? else {
            return Ok((CanvasMountedInstallStep::Pending,0));
        };
        let (step,receipt)=result?;
        semio_framework_job::receive_original_retained_work::<ValueError>(
            cx, RetainedWorkOutcome { result:Ok(RetainedCloneStep::Progress(receipt)), work })?;
        Ok((step,work))
    }).unwrap();
    println!("INSTALL {step:?} {work}");
    (step,work)
}

fn detached_payload(slot: &SceneSlot<'_>) -> Box<dyn CanvasMountedPayload> {
    let owner=SceneOwner {
        kind:ui::SurfaceKind::Canvas2d, host_id:"host".into(), surface_id:"surface".into(),
        window_id:"window".into(), window_generation:3, document_id:5, node:slot.node,
        key:slot.key.clone(), component_generation:slot.component_generation,
    };
    Box::new(CanvasGroupedMountedScene::new(
        CanvasGroupPainter { painted:0, raster:None },
        CanvasSceneUpdate { viewport:Viewport(1.0), owner }, slot.rect, "host".into()))
}

#[test]
fn exact_paid_slot_installs_and_refusals_leave_both_original_boxes() {
    use CanvasMountedInstallStep::{Installed,Pending,Refused,Stale};
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    let stock=RetainedCloneGrant { maximum_items:64, maximum_copy_bytes:1<<22, maximum_capacity_bytes:1<<22, maximum_release_bytes:1<<22, ..GRANT };
    let grant=RetainedCloneGrant { maximum_items:2, ..GRANT };
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),stock,||Some(0),u64::MAX,1<<20);
    let bounds=Rect::new(0.0,0.0,8.0,8.0);
    let node=SceneNode { component_kind:ui::SurfaceKind::Canvas2d, host_id:"host".into(),surface_id:"surface".into() };
    let key="key".to_owned();
    let slot=SceneSlot { node:1, document_id:Some(5), key:&key, component_generation:7, rect:bounds,content:SlotContent::Scene(&node) };
    let second=SceneSlot { node:2, document_id:Some(5), key:&key, component_generation:7, rect:bounds,content:SlotContent::Scene(&node) };
    let mut first=Some(detached_payload(&slot));
    let payload=first.as_deref().unwrap() as *const dyn CanvasMountedPayload as *const ();
    let mut spare=None;
    let mut output=SceneFrameOutput::default();
    assert_eq!(install_turn(&mut caller,grant,&mut output,&mut spare,&mut first,&slot,3),(Pending,0));
    spare=Some(Box::new(CanvasMountedFrameEffects::new()));
    let container=spare.as_deref().unwrap() as *const CanvasMountedFrameEffects;
    assert_eq!(install_turn(&mut caller,grant,&mut output,&mut spare,&mut first,&slot,4),(Stale,0));
    assert_eq!(install_turn(&mut caller,grant,&mut output,&mut spare,&mut first,&second,3),(Stale,0));
    assert_eq!(install_turn(&mut caller,GRANT,&mut output,&mut spare,&mut first,&slot,3),(Pending,0));
    assert_eq!(first.as_deref().unwrap() as *const dyn CanvasMountedPayload as *const (),payload);
    assert_eq!(spare.as_deref().unwrap() as *const CanvasMountedFrameEffects,container);
    assert!(output.is_empty());
    assert_eq!(install_turn(&mut caller,grant,&mut output,&mut spare,&mut first,&slot,3),(Installed,2));
    assert_eq!(caller.receipt().copied_items,2);
    assert!(spare.is_none());
    assert!(first.is_none());
    let mounted=output.get_mut::<CanvasMountedFrameEffects>().unwrap();
    assert_eq!(mounted as *const CanvasMountedFrameEffects,container);
    assert_eq!(mounted.get_mut::<CanvasGroupedMountedScene>(0).unwrap() as *const CanvasGroupedMountedScene as *const (),payload);

    let mut duplicate=Some(detached_payload(&slot));
    assert_eq!(install_turn(&mut caller,grant,&mut output,&mut spare,&mut duplicate,&slot,3),(Refused,0));
    assert!(duplicate.is_some());

    let mut following=Some(detached_payload(&second));
    assert_eq!(install_turn(&mut caller,GRANT,&mut output,&mut spare,&mut following,&second,3),(Installed,2));
    assert_eq!(caller.receipt().copied_items,1);
    assert!(following.is_none());

    assert!(output.seal());
    assert_eq!(install_turn(&mut caller,grant,&mut output,&mut spare,&mut duplicate,&slot,3),(Refused,0));
    assert!(duplicate.is_some());
    for _ in 0..16 {
        if output.is_empty() { break; }
        output.close_step(GRANT).unwrap();
    }
    assert!(output.is_empty());
    caller.retire(stock);
}
