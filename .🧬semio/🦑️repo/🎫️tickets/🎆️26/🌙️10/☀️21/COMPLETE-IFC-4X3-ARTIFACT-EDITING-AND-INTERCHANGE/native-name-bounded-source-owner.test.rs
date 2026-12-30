#[test]
fn exact_source_loan_scans_one_row_and_refuses_cancel_or_window_replacement() {
 for mode in ["ready","cancel","window"] {
  let mut model=crate::io::parse_ifc4x3_step(crate::demo::EXCHANGE_TEXT).unwrap();
  let wall=model.entities.iter().find(|entity|entity.id==16).unwrap().clone();
  model.entities=(0..2048).map(|i|{let mut row=wall.clone();row.id=1000+i;row}).collect();
  model.entities.push(wall);
  let snapshot=Arc::new(model);let revision=[0xab;32];
  let args=serde_json::json!({"entityId":"16","baseName":"Demo Wall","name":"Edited","expectedRevision":"ab".repeat(32),"instanceId":7});
  let mut donor=Some(StagedFormRequest{token:StagedFormToken{action:ACTION.into(),window:"ifc-inspector-1".into(),generation:"1".into(),revision:"ab".repeat(32)},args:semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&args.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()),locale:semio_ui_locale::Locale::En,page:None});
  let mut caller=OriginalWorkFixture::with_identity(semio_framework_job::OperationId(921),semio_framework_job::Generation(1));
  let mut work=NameStageOwner::default();
  assert!(caller.work_turn(grant(),1_000_000,|cx|work.receive(&mut donor,cx)).unwrap());
  let mut result="pending";let mut saw_original=false;
  for _ in 0..100_000 {
   let before=work.index;
   if mode=="cancel"&&before==4{caller.cancel().cancel_now();}
   let window=if mode=="window"&&before==4{"ifc-inspector-2"}else{"ifc-inspector-1"};
   let turn=caller.work_turn(grant(),1_000_000,|cx|work.advance(&snapshot,snapshot.as_ref(),revision,7,Some(window),semio_ui_locale::Locale::En,cx));
   assert!(work.index<=before+1,"one entity per turn");
   if let Some(source)=work.loan.source(){let authority=source.try_authority().unwrap();let borrowed=authority.get().unwrap();assert!(std::ptr::eq(borrowed,snapshot.as_ref()));saw_original=true;}
   match turn {
    Ok(true)=>{result="ready";break},Ok(false)=>{},Err(error)=>{let text=format!("{error:?}");result=if text.contains("name.stage-cancelled"){"cancel"}else if text.contains("name.stage-context"){"window"}else{"unexpected"};break},
   }
  }
  assert!(saw_original);assert_eq!(result,mode);
  if mode=="ready"{
   let selected=caller.work_turn(grant(),1_000_000,|cx|work.prepared(revision,7,Some("ifc-inspector-1"),semio_ui_locale::Locale::En,cx).map(|value|value.map(|(_,entity,_)|entity.id))).unwrap();
   assert_eq!(selected,Some(16));
   assert!(caller.work_turn(grant(),1_000_000,|cx|work.prepared(revision,7,Some("ifc-inspector-2"),semio_ui_locale::Locale::En,cx).map(|value|value.is_some())).is_err());
  }
  caller.retire_owned(work,grant());caller.finish();
 }
}
