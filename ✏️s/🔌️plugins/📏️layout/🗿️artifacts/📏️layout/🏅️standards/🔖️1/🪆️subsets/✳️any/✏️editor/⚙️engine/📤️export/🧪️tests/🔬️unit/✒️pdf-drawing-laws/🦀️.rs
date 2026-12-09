use protocol::{ColdMutation as _,ColdMutationDiff as _,ColdDiffAlgebra as _};
/// ✒️ Actual Drawing issuer reads preserve authored PDF geometry, paint, Unicode and embedded raster samples.
fn original_pdf_fixture(name:&str)->serde_json::Value{let laws:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../📖️drawing-read/🧪️pdf.json")).unwrap();laws["cases"].as_array().unwrap().iter().find(|row|row["name"]==name).unwrap().clone()}
fn original_pdf_snapshot(placed:bool)->semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot{
 let mut snapshot=semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();let transport:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../../../🧬️schema/🧬️mutations/🖊️set-page-background-drawing/🧪️tests/🔣️transport.json")).unwrap();snapshot.background_drawing=Some(semio_framework_pack_json::from_json_str(&transport["cases"][0]["input"]["SetPageBackgroundDrawing"]["drawing"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
 if placed{snapshot.links[0].artifact_kind="s.draw.drawing".into();snapshot.links[0].artifact_ref=snapshot.background_drawing.as_ref().unwrap().handle.target.artifact_id.clone();}else{snapshot.pages[0].width=100.0;snapshot.pages[0].height=50.0;}snapshot
}
fn original_pdf_content(row:&serde_json::Value)->semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot{semio_framework_pack_json::from_json_str(&row["content"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()}
fn original_source_turn(caller:&mut OriginalJobFixtureCaller,mut run:impl FnMut(&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<RetainedCloneStep,semio_framework_value::ValueError>){caller.turn(LAYOUT_EXPORT_FIXTURE_TURN,|cx|{let grant=cx.retained_grant();if let Some((turn,work))=cx.with_original_effect(grant,|_,effect|run(effect))?{semio_framework_job::receive_original_retained_work(cx,semio_framework_value::RetainedWorkOutcome{result:turn.result,work})?;}Ok(())}).unwrap();}
fn with_original_pdf_source<T>(actual:semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot,body:impl FnOnce(&semio_framework_io_ports::ChildAdmissionRead<'_>,&mut OriginalJobFixtureCaller)->T)->T{
 use semio_s_artifact_draw_drawing_model::vector_source::DRAWING_CHILD_VECTOR_READ;
 let payload=Arc::new(actual);let registry=store::os_store::SnapshotReadRegistryHandle::new();let lease=registry.try_issue(Arc::clone(&payload)).unwrap_or_else(|_|panic!("actual original Drawing registry"));let read=store::os_store::snapshot_read::SnapshotRead::new(Arc::clone(&payload),lease);let op=operation();let mut caller=layout_export_fixture_caller(op,op.generation);let mut source={let mut staging=store::os_store::snapshot_read::SnapshotReadSourceStaging::default();staging.begin(read).unwrap_or_else(|_|panic!("original Drawing source admission"));let mut output=None;for _ in 0..LAYOUT_EXPORT_FIXTURE_TURN_BUDGET{if staging.terminal_is_empty(){break}caller.turn(LAYOUT_EXPORT_FIXTURE_TURN,|cx|{let g=cx.retained_grant();if let Some((step,work))=cx.with_original_source_effect(g,|_,effect|staging.step(&mut output,effect))?{cx.consume_work(work);let step=step.result?;cx.consume_retained(step.progress())?;}Ok(())}).unwrap();}assert!(staging.terminal_is_empty());output.expect("original Drawing source output")};
 let result=body(&semio_framework_io_ports::ChildAdmissionRead{source:semio_framework_io_ports::erase_child_admission_source(source.borrow(),0x44524157),admitter:DRAWING_CHILD_VECTOR_READ.admission,vector:DRAWING_CHILD_VECTOR_READ.vector},&mut caller);
 let mut returned=None;let close_grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16384,maximum_capacity_bytes:16384,maximum_release_bytes:16384,maximum_depth:128};for _ in 0..256{if source.terminal_is_empty(){break}let copy=source.next_take_copy_byte_demand().unwrap();let capacity=source.next_take_capacity_byte_demand(close_grant.maximum_copy_bytes).unwrap();let release=source.next_take_release_byte_demand().unwrap();let depth=source.next_take_depth_demand().unwrap();let work=source.next_take_work_demand(4096).unwrap();let loan=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity,maximum_release_bytes:release,maximum_depth:depth};semio_framework_value_clone_source_testing::drive::drive_reply(loan,work,|result|result.as_ref().map_or_else(|error:&semio_framework_value::OriginalRetirementFailure|error.retained_progress(),|step:&RetainedCloneStep|step.progress()),|effect,reply,recover|{if recover{source.recover_take_authority_into(&mut returned,4096,effect,reply)}else{source.take_authority_into(&mut returned,4096,effect,reply)}}).result.unwrap();}assert!(source.terminal_is_empty());let identity=returned.as_ref().and_then(|read:&store::os_store::snapshot_read::SnapshotRead<semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot>|read.lease_identity()).expect("original Drawing read returns its lease");let read=returned.expect("original Drawing read returns");assert!(read.return_to_registry());if registry.has_returned(){drop(registry.try_take(identity.1,identity.2).unwrap());}assert!(registry.terminal_is_empty());drop(payload);let mut close=Some(store::os_store::snapshot_read::SnapshotReadRegistryAliasRetirement::new(registry));for _ in 0..LAYOUT_EXPORT_FIXTURE_TURN_BUDGET{if close.is_none(){break}caller.turn(LAYOUT_EXPORT_FIXTURE_TURN,|cx|{let demand=store::os_store::snapshot_read::snapshot_registry_alias_demands(&close)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|store::os_store::snapshot_read::snapshot_registry_alias_close_step(&mut close,effect))?;Ok(())}).unwrap();}assert!(close.is_none());caller.retire(LAYOUT_EXPORT_FIXTURE_STOCK);result
}
fn original_drawing_pdf(snapshot:&semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot,actual:semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot)->Result<Vec<u8>,String>{
 with_original_pdf_source(actual,|read,caller|{let op=operation();let request=LayoutExportRequest{kind:LayoutExportKind::Pdf,page_id:Some(snapshot.pages[0].id.clone()),snapshot:Arc::new(snapshot.clone()),preflight_json:None,parent_document_id:"actual-layout".into(),canonical_base_revision_hex:"29".repeat(32)};let witness=Arc::clone(&request.snapshot);let mut job=fixture_export_job(op,request);let mut result=Err("original Drawing export did not complete".into());
  for _ in 0..LAYOUT_EXPORT_FIXTURE_TURN_BUDGET{let turn=caller.turn(LAYOUT_EXPORT_FIXTURE_TURN,|cx|Ok(job.advance_original_work(cx,Some(read)))).unwrap();match turn{Ok(LayoutExportWorkTurn::Ready)=>{result=LayoutExportCommit::from_chunks(LayoutExportKind::Pdf,&snapshot.name,job.output_chunks.as_ref().unwrap()).and_then(|all|decode_base64(&all.data));break},Ok(_)=>{},Err(error)=>{result=Err(format!("{error:?}"));break}}}close_job(job,caller);drop(witness);result})
}

fn original_drawing_canvas(snapshot:&semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot,actual:semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot)->(Vec<String>,usize,String){
 use semio_framework_value::{RetainedCloneProgress, retirement::controlled::ControlledRetirement};use semio_s_artifact_layout_layout_engine::scene::drawing_planning::{DrawingSourceAddress,DrawingPlacement,composition::{DrawingCompositionState,DrawingCompositionTurn,canvas}};
 with_original_pdf_source(actual,|read,caller|{let mut state=DrawingCompositionState::new();state.begin(DrawingSourceAddress::Document,DrawingPlacement::Content,semio_s_artifact_layout_layout_model::LayoutBounds{x:0.0,y:0.0,width:snapshot.pages[0].width,height:snapshot.pages[0].height,rotation:0.0}).unwrap();let grant=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:64};let mut paths=Vec::new();let mut glyphs=0;let mut text=String::new();
  for _ in 0..1000000{if !state.has_active(){break}let turn=caller.turn(grant, |cx| {
      let Some((turn, work)) = cx.with_original_source_effect(grant, |_, effect| state.advance(snapshot, read, effect))? else {
          return Ok(Ok(DrawingCompositionTurn::Progress));
      };
      cx.consume_work(work);
      let p = state.last_receipt();
      cx.consume_retained(RetainedCloneProgress {
          copied_items: p.source_items,
          copied_bytes: p.copied_bytes,
          retained_capacity_bytes: p.retained_capacity_bytes,
          released_bytes: p.released_bytes,
      })?;
      Ok(turn)
  }).unwrap();
  match turn.unwrap(){DrawingCompositionTurn::Path{index}=>paths.push(canvas::path_end(state.path(index).unwrap().info.paint).unwrap().as_str().to_owned()),DrawingCompositionTurn::Glyph{label,glyph,..}=>{glyphs+=1;let cluster=state.glyph_cluster(label,glyph).unwrap();if cluster.first_glyph{text.push_str(cluster.text);}},_=>{}}}assert!(!state.has_active());let mut owner=ControlledRetirement::new(state).unwrap_or_else(|_|panic!("original composition retirement"));
  let body=4096;
  for _ in 0..LAYOUT_EXPORT_FIXTURE_TURN_BUDGET {
      if owner.terminal_is_empty() { break; }
      caller.turn(grant, |cx| {
          let demand=owner.selected_demand(body)?;
          semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(body, effect))?;
          Ok(())
      }).unwrap();
  }
  assert!(owner.terminal_is_empty());
  (paths,glyphs,text)})
}
#[test]fn pdf_export_prints_the_background_drawing(){let snapshot=original_pdf_snapshot(false);let bytes=original_drawing_pdf(&snapshot,original_pdf_content(&original_pdf_fixture("background"))).unwrap();assert_pdf_structure(&bytes);assert!(pdf_has_operation(&bytes,"m",&[0.0,50.0])&&pdf_has_operation(&bytes,"l",&[100.0,0.0])&&pdf_has_operation(&bytes,"S",&[]));}
#[test]fn pdf_export_prints_a_styled_plan_stroke(){let snapshot=original_pdf_snapshot(false);let row=original_pdf_fixture("stroke");let(canvas,_,_)=original_drawing_canvas(&snapshot,original_pdf_content(&row));assert!(canvas.iter().any(|row|row.contains("[1,0,0,0.5]")&&row.contains("\"width\":2")));let bytes=original_drawing_pdf(&snapshot,original_pdf_content(&row)).unwrap();assert_pdf_structure(&bytes);assert!(pdf_has_operation(&bytes,"RG",&[1.0,0.0,0.0])&&pdf_has_operation(&bytes,"w",&[2.0]));}
#[test]fn pdf_export_prints_a_filled_plan_path(){let snapshot=original_pdf_snapshot(false);let row=original_pdf_fixture("fill");let(canvas,_,_)=original_drawing_canvas(&snapshot,original_pdf_content(&row));assert!(canvas.iter().any(|row|row.contains("[0,0,1,1]")));let bytes=original_drawing_pdf(&snapshot,original_pdf_content(&row)).unwrap();assert!(pdf_has_operation(&bytes,"rg",&[0.0,0.0,1.0])&&pdf_operations(&bytes).iter().any(|op|op.operator=="f"||op.operator=="B"));}
#[test]fn pdf_export_prints_a_placed_drawing_inside_its_frame(){let snapshot=original_pdf_snapshot(true);let bytes=original_drawing_pdf(&snapshot,original_pdf_content(&original_pdf_fixture("placed"))).unwrap();assert_pdf_structure(&bytes);assert!(pdf_has_operation(&bytes,"m",&[146.0,65.0])&&pdf_has_operation(&bytes,"l",&[186.0,25.0]));}
#[test]fn pdf_export_prints_drawing_text(){let snapshot=original_pdf_snapshot(true);let row=original_pdf_fixture("text");let(_,glyphs,text)=original_drawing_canvas(&snapshot,original_pdf_content(&row));assert!(glyphs>=4);assert!(text.contains("Plan"));let bytes=original_drawing_pdf(&snapshot,original_pdf_content(&row)).unwrap();assert_pdf_structure(&bytes);assert!(pdf_text_compact(&bytes).contains("Plan"));}
#[test]fn pdf_export_prints_original_drawing_samples_as_embedded_rasters(){for rotated in[false,true]{let name=if rotated{"rotated-sample"}else{"sample"};let row=original_pdf_fixture(name);assert_eq!(row["content"]["assets"]["red"]["samples"][0],serde_json::json!([255,0,0,255]));let mut snapshot=original_pdf_snapshot(true);if rotated{let frame=snapshot.pages[0].frames.iter_mut().find(|frame|frame.id()=="frame-image-1").unwrap();let semio_s_artifact_layout_layout_model::Frame::Image{bounds,..}=frame else{panic!("image")};bounds.rotation=std::f64::consts::FRAC_PI_2;}let bytes=original_drawing_pdf(&snapshot,original_pdf_content(&row)).unwrap();assert_pdf_structure(&bytes);let images=pdf_rgb_images(&bytes);assert!(!images.is_empty()&&images.iter().all(|image|image==&(vec![255,0,0],vec![255])),"{name}");}}
#[test]fn pdf_export_prints_edited_drawing_text(){let snapshot=original_pdf_snapshot(false);let actual=original_pdf_content(&original_pdf_fixture("edited-text"));let mutation=semio_s_artifact_draw_drawing_mutations::drawing_op_for_layer_field(&actual,"text","textContent",&semio_framework_value::DslValue::String("Title".into())).expect("actual Draw text mutation");let edited=protocol::apply_diff_cold(mutation.diff(&actual).diff(),&actual).expect("actual shared Drawing text edit");let(_,glyphs,text)=original_drawing_canvas(&snapshot,edited.clone());assert!(glyphs>=5);assert!(text.contains("Title"));let bytes=original_drawing_pdf(&snapshot,edited).unwrap();assert_pdf_structure(&bytes);assert!(pdf_text_compact(&bytes).contains("Title"));}
#[test]fn pdf_export_refuses_group_opacity_without_compositing_owner(){let snapshot=original_pdf_snapshot(false);let error=original_drawing_pdf(&snapshot,original_pdf_content(&original_pdf_fixture("compositing"))).unwrap_err();assert!(error.contains("compositing"),"{error}");}
#[test]fn pdf_export_drawing_without_original_read_is_explicitly_refused(){let snapshot=original_pdf_snapshot(false);assert!(headless_batch_export(LayoutExportKind::Pdf,&snapshot,Some("page-1"),None).is_err());}

#[test]
fn pdf_export_prints_a_front_rect_after_the_image() {
    use semio_s_artifact_layout_layout_mutations_frames::reorder_frame::ReorderFrame;
    use semio_s_artifact_layout_layout_mutations::LayoutMutation;
    use protocol::{ColdMutation, Mutation, MutationDiff};
    let mut snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    for _ in 0..8 {
        let mutation = LayoutMutation::ReorderFrame(ReorderFrame { page_id: "page-1".into(), frame_id: "frame-1".into(), forward: true });
        let outcome = mutation.diff(&snapshot);
        if outcome.diff().pages.is_none() {
            break;
        }
        snapshot = protocol::apply_diff_cold(outcome.diff(), &snapshot).expect("forward");
    }
    let all = headless_batch_export(LayoutExportKind::Pdf, &snapshot, Some("page-1"), None).expect("page pdf");
    let bytes = decode_base64(&all.data).expect("base64 pdf");
    assert_pdf_structure(&bytes);
    let text = String::from_utf8_lossy(&bytes);
    let position = |x: f64, y: f64| pdf_operation_position(&bytes, "m", &[x, y]).unwrap();
    let image = position(136.0, 65.0); let rect = position(10.0, 490.0);
    assert!(rect > image, "the front rectangle follows the image in the content stream");
}

fn dictionary_with_nulls(count:usize)->semio_framework_value_dictionary::QuestionDictionary{semio_framework_value_dictionary::QuestionDictionary{entries:vec![semio_framework_value_dictionary::QuestionDictionaryEntry{question_id:String::new(),value:semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::Null;count])}]}}
fn dictionary_at_json_bytes(count:usize)->semio_framework_value_dictionary::QuestionDictionary{
 let mut dictionary=semio_framework_value_dictionary::QuestionDictionary{entries:(0..8).map(|index|semio_framework_value_dictionary::QuestionDictionaryEntry{question_id:index.to_string(),value:semio_framework_value::DslValue::String(String::new())}).collect()};
 let base=semio_framework_pack_json::to_json_string(&dictionary).len();let mut remaining=count.checked_sub(base).expect("dictionary wrapper fits byte witness");
 for entry in &mut dictionary.entries{let bytes=remaining.min(MAX_LAYOUT_EXPORT_STRING_BYTES);entry.value=semio_framework_value::DslValue::String("a".repeat(bytes));remaining-=bytes;}
 assert_eq!(remaining,0);assert_eq!(semio_framework_pack_json::to_json_string(&dictionary).len(),count);dictionary
}


fn fixture_export_job(operation:Operation,request:LayoutExportRequest)->LayoutExportJob{
 LayoutExportJob::from_admitted(operation,(operation.operation,operation.generation),request,ArtifactOutputChunks::new(MAX_LAYOUT_EXPORT_OUTPUT_BYTES))
}
