
#[test]
fn recorded_raster_action_is_recovered_before_bridge_retirement(){
    let mut job=caller();
    let mut decoder=job.admitted_decoder();
    job.retain_dispatch().unwrap();
    let mut input=bundle();
    input.as_mut().unwrap().raster=Some(VIEWER_RASTER.to_owned());
    let mut owner=None;
    job.turn(STOCK,|cx|{
        assert!(bridge::begin_bridge_on_step(cx,&mut input,&mut owner,[11,12,13],128,100,100)?);
        Ok(())
    }).unwrap();
    let mut bridge=owner.take().unwrap();
    for _ in 0..8 {
        if bridge.rasters_mut().is_some(){break}
        job.turn(STOCK,|cx|{bridge::birth_bridge_on_step(cx,&mut bridge)?;Ok(())}).unwrap();
    }
    let demand=RetirementDemand{copy_bytes:1<<20,capacity_bytes:0,release_bytes:1<<20,depth:128,..Default::default()};
    let mut interrupted=false;
    for _ in 0..10000 {
        if interrupted {break;}
        job.turn_with_decoder(STOCK,&mut decoder,|cx|{
            let mut scope=None;
            assert!(cx.with_native_receiving(&mut scope,|native,_|{
                let raster=bridge.rasters_mut().unwrap();
                let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                    ||raster.interrupt_after_release_for_test(native,demand,100000)
                ));
                match result{
                    Err(_)=>interrupted=true,
                    Ok(Ok(_))=>{},
                    Ok(Err(error))=>return Err(error),
                }
                Ok(())
            })?);
            scope.unwrap().into_result()?;
            cx.settle_receiving_scope()?;
            Ok(())
        }).unwrap();
    }
    assert!(interrupted&&bridge.pending_rasters_mut().is_some());
    let mut refusals=bridge::CanvasSourceNativeRefusals::default();
    let mut released=0;
    for _ in 0..10000 {
        if bridge.pending_rasters_mut().is_none(){break;}
        released+=job.turn_with_decoder(STOCK,&mut decoder,|cx|{
            let before=cx.retained_progress().released_bytes;
            cx.with_original_retirement(|cx|bridge.recover_original_step(&mut refusals,demand,cx))?;
            Ok(cx.retained_progress().released_bytes-before)
        }).unwrap();
    }
    assert!(released>0);
    assert!(bridge.pending_rasters_mut().is_none()&&refusals.recovery.is_none());
