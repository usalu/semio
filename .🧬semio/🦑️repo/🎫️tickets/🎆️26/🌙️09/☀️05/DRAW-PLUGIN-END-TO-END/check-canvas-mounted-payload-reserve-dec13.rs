
fn reserve_turn<T>(
    caller:&mut semio_framework_job::OriginalJobFixtureCaller,
    grant:RetainedCloneGrant,
    run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(T,RetainedCloneProgress),semio_framework_value::ValueError>
) -> (T,RetainedCloneProgress,Option<usize>,u128) {
    use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome,ValueError};
    caller.turn(grant,|cx| {
        let ((result,capacity),work)=cx.with_original_effect(grant,|_,effect| {
            let result=run(effect);
            (result,*effect.actual())
        })?.unwrap();
        let (output,progress)=result?;
        semio_framework_job::receive_original_retained_work::<ValueError>(
            cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;
        Ok((output,progress,capacity,work))
    }).unwrap()
}

#[test]
fn reserve_then_fill_canvas_payload_without_an_inline_allocation() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    let stock=RetainedCloneGrant { maximum_items:64,maximum_copy_bytes:1<<22,maximum_capacity_bytes:1<<22,maximum_release_bytes:1<<22,..GRANT };
    let grant=RetainedCloneGrant { maximum_items:2,..GRANT };
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),stock,||Some(0),u64::MAX,1<<20);
    let no_alloc=RetainedCloneGrant { maximum_capacity_bytes:0,..grant };
    let (_,progress,actual,work)=reserve_turn(&mut caller,no_alloc,|effect| {
        assert!(CanvasMountedPainterSlot::reserve_original(effect)?.is_none());
        Ok(((),Default::default()))
    });
    assert_eq!((progress,actual,work),(Default::default(),None,0));
    let (container,container_birth,actual,work)=reserve_turn(&mut caller,grant,|effect|Ok(reserve_canvas_mounted_container(effect)?.unwrap()));
    assert_eq!((actual,work),(Some(std::mem::size_of::<CanvasMountedFrameEffects>()),1));
    assert_eq!(container_birth.retained_capacity_bytes,actual.unwrap());
    let mut spare=Some(container);
    let (mut backing,born,actual,work)=reserve_turn(&mut caller,grant,|effect|Ok(CanvasMountedPainterSlot::reserve_original(effect)?.unwrap()));
    assert_eq!((actual,work),(Some(std::mem::size_of::<CanvasGroupedMountedScene>()),1));
    assert_eq!(born.retained_capacity_bytes,actual.unwrap());

    let bounds=Rect::new(0.0,0.0,8.0,8.0);
    let node=SceneNode { component_kind:ui::SurfaceKind::Canvas2d,host_id:"host".into(),surface_id:"surface".into() };
    let key="key".to_owned();
    let slot=SceneSlot { node:1,document_id:Some(5),key:&key,component_generation:7,rect:bounds,content:SlotContent::Scene(&node) };
    let owner=SceneOwner { kind:ui::SurfaceKind::Canvas2d,host_id:"host".into(),surface_id:"surface".into(),window_id:"window".into(),
        window_generation:3,document_id:5,node:1,key:key.clone(),component_generation:7 };
    let mut scene=Some(CanvasSceneUpdate { viewport:Viewport(2.0),owner });
    let mut painter=Some(CanvasGroupPainter { painted:0,raster:None });
    let mut tag=Some("host".into());
    let (_,_,_,work)=reserve_turn(&mut caller,no_alloc,|effect| {
        assert!(backing.fill_original(&mut painter,&mut scene,&mut tag,bounds,effect).is_err());
        Ok(((),Default::default()))
    });
    assert_eq!(work,0);
    assert!(painter.is_some() && scene.is_some() && tag.is_some());
    scene.as_mut().unwrap().viewport=Viewport(1.0);
    let (payload,moved,actual,work)=reserve_turn(&mut caller,no_alloc,|effect|
        Ok(backing.fill_original(&mut painter,&mut scene,&mut tag,bounds,effect)?.unwrap()));
    assert_eq!((actual,work),(None,1));
    assert_eq!(moved.retained_capacity_bytes,0);
    assert!(painter.is_none() && scene.is_none() && tag.is_none());
    let mut output=SceneFrameOutput::default();
    let mut payload=Some(payload);
    let (result,_,_,work)=reserve_turn(&mut caller,grant,|effect|install_mounted_canvas_payload(&mut output,&mut spare,&mut payload,&slot,"window",3,effect));
    assert_eq!((result,work),(CanvasMountedInstallStep::Installed,2));
    assert!(spare.is_none() && payload.is_none());
    for _ in 0..16 {
        if output.is_empty() { break; }
        output.close_step(GRANT).unwrap();
    }
    assert!(output.is_empty());

    let (mut abandoned,born,_,_)=reserve_turn(&mut caller,grant,|effect|Ok(CanvasMountedPainterSlot::reserve_original(effect)?.unwrap()));
    let no_release=RetainedCloneGrant { maximum_release_bytes:0,..grant };
    let (closed,progress,actual,work)=reserve_turn(&mut caller,no_release,|effect|abandoned.close_original(effect));
    assert_eq!((closed,progress,actual,work),(false,Default::default(),None,0));
    let (closed,drop,actual,work)=reserve_turn(&mut caller,grant,|effect|abandoned.close_original(effect));
    assert_eq!((closed,actual,work),(true,None,1));
    assert_eq!(drop.released_bytes,born.retained_capacity_bytes);
    caller.retire(stock);
}
