#[test]
fn mounted_producer_retires_stale_viewer_without_publishing(){
    use semio_framework_job::InteractiveJobCloseStep;
    let mut job=caller();
    let mut decoder=job.admitted_decoder();
    job.retain_dispatch().unwrap();
    let mut producer=CanvasMountedProducer::new(limits());
    let scene=ui::UiComponentSceneNode{component_kind:ui::SurfaceKind::Canvas2d,canvas_2d:Some(ui::Canvas{
        layers_json:VIEWER_LAYERS.to_owned(),overlay_layers_json:None,raster_sources_json:Some(VIEWER_RASTER.to_owned()),
    })};
    let slot=SceneSlot{node:3,document_id:Some(4),component_generation:7,content_revision:8,rect:Rect{size:120},content:scene_slots::SlotContent::Scene(&scene)};
    let mut output=SceneFrameOutput::default();
    for _ in 0..32 {
        assert_eq!(job.turn_with_decoder(STOCK,&mut decoder,|cx|
            producer.prepare_original_step(&slot,&mut output,"view",5,6,cx)
        ).unwrap(),UiDocumentProducerStep::Pending);
    }
    assert!(producer.progress_witness()>0&&!producer.terminal_is_empty());
    let revised=SceneSlot{content_revision:slot.content_revision+1,..slot};
    assert_eq!(job.turn_with_decoder(STOCK,&mut decoder,|cx|
        producer.prepare_original_step(&revised,&mut output,"view",5,6,cx)
    ).unwrap(),UiDocumentProducerStep::Stale);
    let mut closed=false;
    for _ in 0..10000 {
        if matches!(job.turn_with_decoder(STOCK,&mut decoder,|cx|
            cx.with_original_retirement(|cx|producer.close_original_step(cx))
        ).unwrap(),InteractiveJobCloseStep::Complete{..}){closed=true;break;}
    }
    assert!(closed&&producer.terminal_is_empty());
    assert_eq!((output.layers,output.rasters),(0,0));
    for _ in 0..10000 {
        if decoder.terminal_is_empty(){break;}
        job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{
            decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
            decoder.close_on_source(cx)?;
            Ok(())
        })).unwrap();
    }
    assert!(decoder.terminal_is_empty());
    job.retire(STOCK);
}
