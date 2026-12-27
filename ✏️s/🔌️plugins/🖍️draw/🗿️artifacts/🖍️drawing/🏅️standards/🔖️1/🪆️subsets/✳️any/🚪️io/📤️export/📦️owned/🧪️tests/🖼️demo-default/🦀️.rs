//! 🖼️ The registered Demo's default extent progresses under the mounted preparation grant.
use super::*;

#[semio_framework_async_macros::async_test]
async fn drawing_default_demo_png_progresses_under_mounted_grant() {
 let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🖼️demo-default/🔣️.json")).unwrap();
 let work:serde_json::Value=serde_json::from_str(include_str!("../../../../../✏️editor/🎮️commands/📤️export-document/🧪️tests/🧫️fixtures/📦️transport/⏱️work.json")).unwrap();
 let document=semio_s_artifact_draw_drawing_model::io::text::snapshot::parse_dsl(semio_s_artifact_draw_drawing_examples::demo::PRIMARY_TEXT).unwrap();
 let board=document.artboard.as_ref().unwrap();assert_eq!((board.width,board.height),(law["width"].as_f64().unwrap(),law["height"].as_f64().unwrap()));
 let envelope=store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot,semio_s_artifact_draw_drawing_mutations::DrawingMutation>("drawing.drawing","default-demo-png",document,None,&::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
 let mut issuer=Store::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope,protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();
 issuer.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().unwrap());
 let generation=issuer.generation();let revision=issuer.content_revision_now();let route=(semio_s_artifact_draw_drawing_model::DRAWING_DIALECT.into(),target("png"));
 let options=DslValue::Null;let metadata=ControlledRetirement::new(SerializerMetadata{route,options,failure:None}).unwrap_or_else(|_|unreachable!());
 let mut job=Box::new(DrawingOwnedSerializerJob{producer:ExportProducer::new(issuer.snapshot_read().unwrap(),ExportOptions{format:"png",width:None,height:None,transparent:law["transparent"].as_bool().unwrap(),scale:None,selection:Vec::new()}),metadata,generation,revision,finished:false,closing:false,cancelled:false,failed:false,outcomes:DrawingJobOutcomes::new()});
 let grant=semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;let fuel=work["unitsPerStep"].as_u64().unwrap();let mut caller=serializer_caller(32,generation);let mut silent=0u64;let mut last_paid=None;let mut complete=false;
 for turn in 0..law["maximumTurns"].as_u64().unwrap(){
  let (step,stage,spent,progressed)=caller.turn(grant,|cx|cx.with_original_work_loan(fuel,cx.original_absolute_deadline_us(),|cx|{let before=(cx.fuel_remaining(),cx.retained_progress());let step=job.advance_serialization(cx);Ok((step,cx.stage(),before.0-cx.fuel_remaining(),before.1!=cx.retained_progress()))})).unwrap();
  if spent>0||progressed{silent=0;last_paid=Some((turn,stage,spent));}else{silent+=1;}
  if silent>=law["maximumSilentTurns"].as_u64().unwrap(){let demand=job.producer.raster.as_ref().map(|raster|raster.next_work_demand());panic!("default Demo PNG stalled: stage={stage} demand={demand:?} grant={grant:?} last_paid={last_paid:?}");}
  match step{OwnedSerializerStep::Pending=>{},OwnedSerializerStep::Complete=>{complete=true;break},other=>panic!("default Demo PNG failed: stage={stage} step={other:?} fault={:?}",job.fault().map(|fault|fault.message.as_str()))}
 }
 assert!(complete,"default Demo PNG exceeded turn bound; phase={} last_paid={last_paid:?} grant={grant:?}",job.producer.phase);
 let output=job.output().unwrap();let bytes=(0..output.page_count()).flat_map(|index|output.page(index).unwrap().iter().copied()).collect::<Vec<_>>();
 let mut reader=png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();let mut pixels=vec![0;reader.output_buffer_size()];let info=reader.next_frame(&mut pixels).unwrap();
 assert_eq!((info.width,info.height),(law["width"].as_u64().unwrap() as u32,law["height"].as_u64().unwrap() as u32));assert!(pixels[..info.buffer_size()].chunks_exact(4).any(|pixel|pixel[3]!=0));
 close_job(job,&mut issuer,&mut caller);caller.retire_exact();
 for format in law["cadFormats"].as_array().unwrap().iter().map(|value|value.as_str().unwrap()){
  let request=OwnedSerializerRequest{source:issuer.snapshot_read().unwrap().into_erased(),route:(semio_s_artifact_draw_drawing_model::DRAWING_DIALECT.into(),target(format)),generation,revision,options:DslValue::Null,children:None};
  let mut cad=serializer_admit(request,grant,if format=="dxf"{"dxf"}else{"dwg"}).unwrap_or_else(|refusal|panic!("CAD admission: {}",refusal.error)).job;let mut cad_caller=serializer_caller(33,generation);let mut denied=grant;denied.maximum_capacity_bytes=law["titleBytes"].as_u64().unwrap() as usize-1;
  let (step,_,spent)=advance_observed(&mut *cad,&mut cad_caller,1,denied);assert_eq!(step,OwnedSerializerStep::Pending);assert_eq!(spent,0);
  let (step,_,spent)=advance_observed(&mut *cad,&mut cad_caller,1,grant);assert_eq!(step,OwnedSerializerStep::Pending);assert_eq!(spent,1);
  denied=grant;denied.maximum_copy_bytes=0;let (step,_,spent)=advance_observed(&mut *cad,&mut cad_caller,1,denied);assert_eq!(step,OwnedSerializerStep::Pending);assert_eq!(spent,0);
  let mut partial=grant;partial.maximum_copy_bytes=law["titleBytes"].as_u64().unwrap() as usize-1;let (step,_,spent)=advance_observed(&mut *cad,&mut cad_caller,1,partial);assert_eq!(step,OwnedSerializerStep::Pending);assert_eq!(spent,1);
  cad_caller.cancel().cancel().await;close_job(cad,&mut issuer,&mut cad_caller);cad_caller.retire_exact();
 }
 for _ in 0..1_000_000{if issuer.close_owned_terminal_is_empty(){break}let demand=issuer.close_owned_demands(4096).unwrap();effect_turn(retirement_grant(demand),|effect|progress(issuer.close_owned_step(effect)));}assert!(issuer.close_owned_terminal_is_empty());
}

#[semio_framework_async_macros::async_test]
async fn drawing_cad_layer_names_arrive_character_for_character_over_single_unit_turns() {
 let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🖼️demo-default/🔣️.json")).unwrap();let growth:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🖼️canvas-growth/🔣️.json")).unwrap();
 let names=law["layerNames"].as_array().unwrap().iter().map(|name|name.as_str().unwrap().to_owned()).collect::<Vec<_>>();
 let layers=names.iter().enumerate().map(|(index,name)|{let identity=semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(format!("named-{index}").into()).expect("nonempty authored identity");let mut layer=serde_json::to_value(semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(identity,name.as_str())).unwrap();layer["rect"]=growth["rect"].clone();serde_json::from_value(layer).unwrap()}).collect::<Vec<_>>();
 let document=DrawingSnapshot{layers:layers.into(),..Default::default()};
 let envelope=store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot,semio_s_artifact_draw_drawing_mutations::DrawingMutation>("drawing.drawing","cad-layer-names",document,None,&::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).unwrap();
 let mut issuer=Store::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope,protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();issuer.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().unwrap());
 let generation=issuer.generation();let revision=issuer.content_revision_now();let grant=semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;
 for format in law["cadFormats"].as_array().unwrap().iter().map(|value|value.as_str().unwrap()){
  let format:&'static str=if format=="dxf"{"dxf"}else{"dwg"};let mut outputs=Vec::new();
  for (operation,fuel) in [(36,1),(37,1<<16)]{
   let metadata=ControlledRetirement::new(SerializerMetadata{route:(semio_s_artifact_draw_drawing_model::DRAWING_DIALECT.into(),target(format)),options:DslValue::Null,failure:None}).unwrap_or_else(|_|unreachable!());
   let mut job=Box::new(DrawingOwnedSerializerJob{producer:ExportProducer::new(issuer.snapshot_read().unwrap(),ExportOptions{format,width:None,height:None,transparent:true,scale:None,selection:Vec::new()}),metadata,generation,revision,finished:false,closing:false,cancelled:false,failed:false,outcomes:DrawingJobOutcomes::new()});
   let mut caller=serializer_caller(operation,generation);let mut turns=0u64;
   loop{match advance_observed(&mut *job,&mut caller,fuel,grant).0{OwnedSerializerStep::Pending=>{turns+=1;assert!(turns<law["maximumTurns"].as_u64().unwrap(),"{format} export did not finish")},OwnedSerializerStep::Complete=>break,other=>panic!("{format} export failed: {other:?}")}}
   if fuel==1{assert!(turns>16,"{format} export was not split into small turns");}
   let output=job.output().unwrap();outputs.push((0..output.page_count()).flat_map(|index|output.page(index).unwrap().iter().copied()).collect::<Vec<_>>());
   close_job(job,&mut issuer,&mut caller);caller.retire_exact();
  }
  assert_eq!(outputs[0],outputs[1],"{format} bytes depend on the turn size");
  if format=="dxf"{assert!(outputs[0].is_ascii(),"an R12 DXF is ASCII: characters outside it are escaped");let text=std::str::from_utf8(&outputs[0]).unwrap();
   for name in &names{let escaped=name.chars().map(|character|if character.is_ascii(){character.to_string()}else{character.encode_utf16(&mut [0;2]).iter().map(|unit|format!("\\U+{unit:04X}")).collect()}).collect::<String>();assert!(text.lines().any(|line|line==escaped),"DXF lost a character of layer name {name}");}}
 }
 for _ in 0..1_000_000{if issuer.close_owned_terminal_is_empty(){break}let demand=issuer.close_owned_demands(4096).unwrap();effect_turn(retirement_grant(demand),|effect|progress(issuer.close_owned_step(effect)));}assert!(issuer.close_owned_terminal_is_empty())
}

#[semio_framework_async_macros::async_test]
async fn drawing_without_artboard_grows_the_png_canvas_to_its_content() {
 let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🖼️canvas-growth/🔣️.json")).unwrap();
 let identity=semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("wide".to_string().into()).expect("nonempty authored identity");
 let mut layer=serde_json::to_value(semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(identity,"wide")).unwrap();layer["rect"]=law["rect"].clone();
 let document=DrawingSnapshot{layers:vec![serde_json::from_value(layer).unwrap()].into(),..Default::default()};
 let envelope=store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot,semio_s_artifact_draw_drawing_mutations::DrawingMutation>("drawing.drawing","canvas-growth",document,None,&::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
 let mut issuer=Store::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope,protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();issuer.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().unwrap());
 let generation=issuer.generation();let revision=issuer.content_revision_now();let metadata=ControlledRetirement::new(SerializerMetadata{route:(semio_s_artifact_draw_drawing_model::DRAWING_DIALECT.into(),target("png")),options:DslValue::Null,failure:None}).unwrap_or_else(|_|unreachable!());
 let mut job=Box::new(DrawingOwnedSerializerJob{producer:ExportProducer::new(issuer.snapshot_read().unwrap(),ExportOptions{format:"png",width:None,height:None,transparent:true,scale:None,selection:Vec::new()}),metadata,generation,revision,finished:false,closing:false,cancelled:false,failed:false,outcomes:DrawingJobOutcomes::new()});
 let grant=semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;let mut caller=serializer_caller(35,generation);let mut complete=false;
 for _ in 0..law["maximumTurns"].as_u64().unwrap(){match advance_observed(&mut *job,&mut caller,1,grant).0{OwnedSerializerStep::Pending=>{},OwnedSerializerStep::Complete=>{complete=true;break},other=>panic!("canvas growth PNG failed: {other:?}")}}
 assert!(complete);
 let output=job.output().unwrap();let bytes=(0..output.page_count()).flat_map(|index|output.page(index).unwrap().iter().copied()).collect::<Vec<_>>();
 let reader=png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
 assert_eq!((reader.info().width,reader.info().height),(law["width"].as_u64().unwrap() as u32,law["height"].as_u64().unwrap() as u32));
 close_job(job,&mut issuer,&mut caller);caller.retire_exact();
 for _ in 0..1_000_000{if issuer.close_owned_terminal_is_empty(){break}let demand=issuer.close_owned_demands(4096).unwrap();effect_turn(retirement_grant(demand),|effect|progress(issuer.close_owned_step(effect)));}assert!(issuer.close_owned_terminal_is_empty());
}
