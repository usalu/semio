#[test]
fn mounted_overlay_route_is_paid_bound_and_rejects_change(){
 let mut job=caller();let mut decoder=job.admitted_decoder();let mut producer=CanvasMountedProducer::new(limits());
 let scene=ui::UiComponentSceneNode{component_kind:ui::SurfaceKind::Canvas2d,canvas_2d:Some(ui::Canvas{layers_json:VIEWER_LAYERS.to_owned(),overlay_layers_json:None,raster_sources_json:Some(VIEWER_RASTER.to_owned())})};
 let slot=SceneSlot{node:3,document_id:Some(4),component_generation:7,content_revision:8,source_stamp:17,tree_incarnation:41,rect:Rect{size:120},content:scene_slots::SlotContent::Scene(&scene)};
 let mut output=SceneFrameOutput::default();let mut tiny=STOCK;tiny.maximum_items=0;
 let step=job.turn_with_decoder(tiny,&mut decoder,|cx|producer.prepare_original_step(&slot,&mut output,"view",5,6,true,cx)).unwrap();assert_eq!(step,UiDocumentProducerStep::Pending);assert_eq!(producer.progress_witness(),0);
 let step=job.turn_with_decoder(STOCK,&mut decoder,|cx|producer.prepare_original_step(&slot,&mut output,"view",5,6,true,cx)).unwrap();assert_eq!(step,UiDocumentProducerStep::Pending);assert_eq!(producer.progress_witness(),1);
 let step=job.turn_with_decoder(STOCK,&mut decoder,|cx|producer.prepare_original_step(&slot,&mut output,"view",5,6,false,cx)).unwrap();assert_eq!(step,UiDocumentProducerStep::Stale);assert_eq!(producer.progress_witness(),1);assert!(producer.terminal_is_empty());
 for _ in 0..10000{if decoder.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap()}assert!(decoder.terminal_is_empty());job.retire(STOCK);
}

#[test]
fn mounted_overlay_route_reaches_scoped_painter(){
 let mut job=caller();let mut decoder=job.admitted_decoder();let mut config=limits();config.painter.overlay=false;let mut producer=CanvasMountedProducer::new(config);
 let scene=ui::UiComponentSceneNode{component_kind:ui::SurfaceKind::Canvas2d,canvas_2d:Some(ui::Canvas{layers_json:VIEWER_LAYERS.to_owned(),overlay_layers_json:None,raster_sources_json:Some(VIEWER_RASTER.to_owned())})};
 let slot=SceneSlot{node:3,document_id:Some(4),component_generation:7,content_revision:8,source_stamp:17,tree_incarnation:41,rect:Rect{size:120},content:scene_slots::SlotContent::Scene(&scene)};
 let mut output=SceneFrameOutput::default();let mut installed=false;
 for _ in 0..10000{let step=job.turn_with_decoder(STOCK,&mut decoder,|cx|producer.prepare_original_step(&slot,&mut output,"view",5,6,true,cx)).unwrap();if step==UiDocumentProducerStep::Installed{installed=true;break}assert_eq!(step,UiDocumentProducerStep::Pending)}assert!(installed);
 let mut painter=output.held.take().unwrap();assert!(painter.overlay);assert!(painter.matches_overlay_route(true));assert!(!painter.matches_overlay_route(false));
 job.turn(STOCK,|cx|{let(result,work)=cx.with_original_source_effect(STOCK,|_,effect|painter.ops.close_original(effect))?.unwrap();let(closed,progress)=result?;assert!(closed);semio_framework_job::receive_original_retained_work::<semio_framework_value::ValueError>(cx,semio_framework_value::RetainedWorkOutcome{result:Ok(semio_framework_value::RetainedCloneStep::Progress(progress)),work})?;Ok(())}).unwrap();drop(painter);
 for _ in 0..10000{if decoder.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap()}assert!(decoder.terminal_is_empty());job.retire(STOCK);
}
