#[test]
fn visual_scope_producer_uses_bounded_exact_input_facts(){
 let cases:&[&str]=&[VISUAL_CASES];
 for (index,json) in cases.iter().enumerate(){
  let mut job=caller();let mut decoder=job.admitted_decoder();let mut config=limits();config.painter.checkerboard=true;config.painter.empty=false;
  let mut producer=CanvasMountedProducer::new(config);
  let scene=ui::UiComponentSceneNode{component_kind:ui::SurfaceKind::Canvas2d,canvas_2d:Some(ui::Canvas{layers_json:(*json).to_owned(),overlay_layers_json:None,raster_sources_json:None})};
  let slot=SceneSlot{node:3,document_id:Some(4),component_generation:7,content_revision:8,rect:Rect{size:120},content:scene_slots::SlotContent::Scene(&scene)};
  let mut output=SceneFrameOutput::default();let mut installed=false;
  for _ in 0..10000{let result=job.turn_with_decoder(STOCK,&mut decoder,|cx|producer.prepare_original_step(&slot,&mut output,"view",5,6,cx)).unwrap();if result==UiDocumentProducerStep::Installed{installed=true;break}assert_eq!(result,UiDocumentProducerStep::Pending)}
  assert!(installed,"case {index} did not install");let mut painter=output.held.take().unwrap();
  assert_eq!(painter.ops.visual_facts(&painter.layers),Some((painter.checkerboard,painter.empty)));
  println!("visual {} {} {}",index,u8::from(painter.checkerboard),u8::from(painter.empty));
  job.turn(STOCK,|cx|{let(result,work)=cx.with_original_source_effect(STOCK,|_,effect|painter.ops.close_original(effect))?.unwrap();let(closed,progress)=result?;assert!(closed);semio_framework_job::receive_original_retained_work::<semio_framework_value::ValueError>(cx,semio_framework_value::RetainedWorkOutcome{result:Ok(semio_framework_value::RetainedCloneStep::Progress(progress)),work})?;Ok(())}).unwrap();
  drop(painter);assert!(producer.terminal_is_empty());
  for _ in 0..10000{if decoder.terminal_is_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap()}
  assert!(decoder.terminal_is_empty());job.retire(STOCK);
 }
}
