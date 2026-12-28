//! 🧪 The worksheet worker captures and returns the actual mounted Store read.
use super::*;
use semio_plugin::{AppOperationContext,retained_command::ArtifactCommandSnapshotRead};
use std::cell::RefCell;

use semio_s_artifact_stdio_xlsx_base_commands::retained_source;

use semio_s_artifact_stdio_xlsx_base_commands::lookup::discovery::{WorksheetDiscoveryStep, WorksheetDiscoveryWork};
#[semio_framework_async_macros::async_test]
async fn worksheet_worker_retains_and_closes_the_original_store_read(){
 mounted_worksheet_source_case(false).await;
}

#[semio_framework_async_macros::async_test]
async fn worksheet_worker_resumes_and_materializes_the_original_store_address(){
 mounted_worksheet_source_case(true).await;
}

#[semio_framework_async_macros::async_test]
async fn worksheet_command_owner_closes_with_its_read_inside_the_revision(){
 mounted_worksheet_command_owner(false,false,None,None).await;
}

#[semio_framework_async_macros::async_test]
async fn worksheet_command_owner_delivers_and_retires_the_original_preview(){
 mounted_worksheet_command_owner(true,false,None,None).await;
}

#[semio_framework_async_macros::async_test]
async fn worksheet_command_owner_authors_the_original_creation_row(){
 mounted_worksheet_command_owner(true,true,None,None).await;
}

#[semio_framework_async_macros::async_test]
async fn worksheet_command_owner_cancels_during_original_anchor_input(){
 mounted_worksheet_command_owner(true,false,Some(12),None).await;
}

#[semio_framework_async_macros::async_test]
async fn worksheet_command_owner_cancels_the_original_insertion_revision(){
 for cut in [2,14]{
  mounted_worksheet_command_owner(true,false,None,Some(cut)).await;
 }
}

async fn mounted_worksheet_command_owner(finish:bool,author:bool,cancel_at:Option<u64>,revision_cancel_at:Option<u64>){
 use semio_s_artifact_stdio_xlsx_base_commands::{
  XlsxEditorCommand, array_preview::{ArrayVacancyScan, NumericPreview}, retained_source::preview_close::ArrayPreviewRetirement,
  worksheet_work::{ArrayWorksheetStep, ArrayWorksheetWork},
 };
 use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
 let mut app=mounted_xlsx().await;
 mounted_load_workbook(&mut app,&fixture).await;
 let store=&app.0.stores.store;
 let generation=store.generation();
 let revision=store.content_revision();
 let owner=store.snapshot_root();
 let outstanding=store.outstanding_snapshot_read_count();
 let issued=store.snapshot_read_original().expect("mounted source");
 let lease=issued.lease_identity().expect("original issuer lease");
 let original=RefCell::new(Some(issued));
 let operation=AppOperationContext{
  app_instance_id:1,parent_document_id:"source".into(),operation_id:1,generation,
  canonical_base_revision:revision,retained:mounted_laws::OriginalFixtureCaller::event_stock(),
  authoring_seed:"source".into(),
 };
 let mut caller=mounted_laws::OriginalFixtureCaller::admit().expect("original host caller");
 let carrier=caller.host_turn(|cx|ArtifactCommandSnapshotRead::borrow_original(&original,&operation,cx).map_err(Into::into)).unwrap();
 let mut command=SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula{
  sheet_name:fixture["targetSheet"].as_str().unwrap().into(),range:"B2:B4".into(),value:"=1+2".into(),
 });
 let mut worker=ArrayWorksheetWork::default();
 let mut preview=None;
 for received in [false,true]{
  assert_eq!(caller.host_turn(|cx|{
   let mut grant=cx.retained_grant();grant.maximum_items=1;
   cx.with_retained_loan(grant,|cx|worker.receive(&mut command,cx))
  }).expect("original command receipt"),received);
 }
 let mut saw_read=false;
 let mut in_flight=false;
 let mut last_step=None;
 for _ in 0..fixture["maxTurns"].as_u64().unwrap(){
  let step=caller.host_turn(|cx|{
   let mut grant=cx.retained_grant();grant.maximum_items=1;
   let demand=worker.demand(grant.maximum_copy_bytes)?;
   assert!(grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes);
   cx.with_retained_loan(grant,|cx|worker.advance(&carrier,&owner,&mut preview,cx))
  }).expect("original worksheet command turn");
  last_step=Some(step);
  if step==ArrayWorksheetStep::PreviewReady{
   assert!(finish);
   break;
  }
  assert!(matches!(step,ArrayWorksheetStep::InputProgress|ArrayWorksheetStep::WorksheetProgress|ArrayWorksheetStep::PreparationProgress|ArrayWorksheetStep::Waiting));
  if let Some(read)=worker.original_read(){
   assert_eq!(read.lease(),Some(lease));
   saw_read=true;
  }else if saw_read{
   in_flight=true;
   if !finish{break;}
  }
 }
 assert!(in_flight&&original.borrow().is_none(),"worksheet source failed to transfer: last step {last_step:?}, saw read {saw_read}, in flight {in_flight}");
 if finish{
  let original_preview=preview.as_ref().expect("paid preview delivery");
  assert!(original_preview.matches_snapshot(&owner));
  assert_eq!(original_preview.formula(),Some("1+2"));
  let original_formula=original_preview.formula().unwrap().as_ptr();
  let read=worker.original_read().expect("original issuer through preview close");
  assert_eq!(read.lease(),Some(lease));
  let mut numeric=None;
  let mut vacancy=ArrayVacancyScan::default();
  let denied=caller.host_turn(|cx|{
   let mut grant=cx.retained_grant();grant.maximum_items=1;grant.maximum_copy_bytes=NumericPreview::receive_demand().copy_bytes-1;
   cx.with_retained_loan(grant,|cx|worker.advance_numeric_preview(&carrier,&owner,&mut preview,&mut numeric,&mut vacancy,cx))
  }).expect("short numeric preview grant");
  assert!(!denied&&numeric.is_none()&&preview.is_some());
  let mut ready=false;
  for _ in 0..fixture["maxTurns"].as_u64().unwrap(){
   let (done,copied)=caller.host_turn(|cx|{
    let mut grant=cx.retained_grant();grant.maximum_items=1;
    let before=cx.retained_progress().copied_items;
    let done=cx.with_retained_loan(grant,|cx|worker.advance_numeric_preview(&carrier,&owner,&mut preview,&mut numeric,&mut vacancy,cx))?;
    Ok((done,cx.retained_progress().copied_items-before))
   }).expect("paid numeric vacancy turn");
   assert!(copied<=1);
   if done{ready=true;break;}
  }
  assert!(ready&&preview.is_none());
  let numeric=numeric.as_mut().expect("retained numeric preview");
  use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::array_anchor_work::ArrayAnchorWork;
  let maximum=fixture["maxTurns"].as_u64().unwrap();
  let mut anchor=ArrayAnchorWork::default();
  let denied=caller.host_turn(|cx|{
   let mut grant=cx.retained_grant();grant.maximum_items=1;grant.maximum_copy_bytes=0;
   cx.with_retained_loan(grant,|cx|anchor.advance(numeric,read,generation,revision,&owner,cx))
  }).expect("short original assembly grant");
  assert!(!denied);
  let mut staged=false;
  for _ in 0..cancel_at.unwrap_or(maximum){
   let (done,copied)=caller.host_turn(|cx|{
    let mut grant=cx.retained_grant();grant.maximum_items=1;
    let demand=anchor.demand(numeric,read)?;
    grant.maximum_copy_bytes=demand.copy_bytes;
    grant.maximum_capacity_bytes=demand.capacity_bytes;
    grant.maximum_release_bytes=demand.release_bytes;
    let before=cx.retained_progress().copied_items;
    let done=cx.with_retained_loan(grant,|cx|anchor.advance(numeric,read,generation,revision,&owner,cx))?;
    Ok((done,cx.retained_progress().copied_items-before))
   }).expect("original assembly turn");
   assert!(copied<=1);
   if done{staged=true;break;}
  }
  assert_eq!(staged,cancel_at.is_none());
  use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::array_creation_publication::ArrayCreationPublication;
  let mut publication=ArrayCreationPublication::default();
  if staged{
   let (staging,target,parts,row)=anchor.insertion_slots();
   assert!(parts.is_none()&&row.is_none());
   assert!(staging.staged_node().is_some());
   let expected_revision={
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{
     cell_address::xlsx_worksheet_address,create_array_formula::CreateArrayFormula,recalculation::xlsx_apply_array_creation,
    };
    let sheet=fixture["targetSheet"].as_str().unwrap();
    let worksheet=xlsx_worksheet_address(&owner,sheet).unwrap();
    let creation=CreateArrayFormula{dynamic:false,worksheet,first_row:2,first_col:1,last_row:4,last_col:1,formula:"1+2".into()};
    let materialized=xlsx_apply_array_creation(&owner,&creation).expect("materialized array edit");
    xlsx_worksheet_address(&materialized,sheet).expect("materialized worksheet digest").revision
   };
   mounted_anchor_revision(&mut caller,&mut worker,staging,target,&carrier,&owner,&expected_revision,numeric,&mut publication,maximum,revision_cancel_at);
  }
  let read=worker.original_read().expect("restored worksheet source after revision");
  let mut closed=false;
  for _ in 0..maximum{
   let (done,copied)=caller.host_turn(|cx|cx.with_original_retirement(|cx|{
    let mut grant=cx.retained_grant();grant.maximum_items=1;
    let demand=anchor.close_demand(numeric,grant.maximum_copy_bytes)?;
    grant.maximum_copy_bytes=demand.copy_bytes;
    grant.maximum_capacity_bytes=demand.capacity_bytes;
    grant.maximum_release_bytes=demand.release_bytes;
    let before=cx.retained_progress().copied_items;
    let done=cx.with_retained_loan(grant,|cx|anchor.close(numeric,read,cx))?;
    Ok((done,cx.retained_progress().copied_items-before))
   })).expect("original assembly close turn");
   assert!(copied<=1);
   if done{closed=true;break;}
  }
  assert!(closed);
  if author{
   mounted_author_array(&mut caller,numeric,read,&owner,&mut publication,original_formula,maximum);
  }else{
   let mut numeric_closed=false;
   for _ in 0..fixture["maxTurns"].as_u64().unwrap(){
    if caller.host_turn(|cx|cx.with_original_retirement(|cx|numeric.close_preview_step(read,cx))).expect("paid numeric preview close"){
     numeric_closed=true;break;
    }
   }
   assert!(numeric_closed);
   assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|numeric.return_preview(read,&mut preview,cx))).expect("original preview handback"));
   assert_eq!(preview.as_ref().and_then(|preview|preview.formula()),Some("1+2"));
   assert_eq!(preview.as_ref().and_then(|preview|preview.formula()).unwrap().as_ptr(),original_formula);
   let mut close=None;
   assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|{
    let mut grant=cx.retained_grant();grant.maximum_items=1;
    cx.with_retained_loan(grant,|cx|ArrayPreviewRetirement::receive(read,&mut preview,&mut close,cx))
   })).expect("paid preview retirement birth"));
   for _ in 0..fixture["maxTurns"].as_u64().unwrap(){
    let retirement=close.as_mut().expect("live retirement owner");
    if retirement.is_empty(){break;}
    caller.host_turn(|cx|cx.with_original_retirement(|cx|{
     let mut grant=cx.retained_grant();grant.maximum_items=1;
     let demand=retirement.demand(grant.maximum_copy_bytes)?;
     assert!(grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes);
     cx.with_retained_loan(grant,|cx|retirement.close_step(read,cx).map(|_|()))
    })).expect("paid preview retirement");
   }
   assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|{
    let mut grant=cx.retained_grant();grant.maximum_items=1;
    cx.with_retained_loan(grant,|cx|ArrayPreviewRetirement::retire(&mut close,read,cx))
   })).expect("paid preview retirement slot close"));
  }
 }
 assert!(preview.is_none());
 for _ in 0..fixture["maxTurns"].as_u64().unwrap(){
  if worker.terminal_is_empty(){break;}
  caller.host_turn(|cx|cx.with_original_retirement(|cx|{
   let mut grant=cx.retained_grant();grant.maximum_items=1;
   let demand=worker.close_demand(grant.maximum_copy_bytes)?;
   assert!(grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes);
   cx.with_retained_loan(grant,|cx|worker.close_step(cx).map(|_|()))
  })).expect("original worksheet command close without snapshot input");
 }
 assert!(worker.terminal_is_empty());
 assert_eq!(store.outstanding_snapshot_read_count(),outstanding);
 assert_eq!((store.generation(),store.content_revision()),(generation,revision));
 caller.retire_host().expect("original host retirement");
}



#[semio_framework_async_macros::async_test]
async fn worksheet_creation_work_drives_original_command_to_emission_and_closes(){
 use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
 use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::array_command_job::XlsxArrayCreationCommandWork;
 use semio_plugin::{HistoryView,NoConfig,plugin_app_close_prelude::InteractionHoverState,retained_command::{ArtifactCommandInputs,ArtifactCommandWork,ArtifactCommandWorkStep,__job::InteractiveJobCloseStep}};
 use semio_os_kernel::{InteractionState,OpBinary,os_store::one_item::ArtifactStoreOneItemFootprint};
 use semio_s_artifact_stdio_xlsx_base_commands::XlsxEditorCommand;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
 let mut app=mounted_xlsx().await;
 mounted_load_workbook(&mut app,&fixture).await;
 let store=&app.0.stores.store;
 let owner=store.snapshot_root();
 let reads=store.outstanding_snapshot_read_count();
 let original=RefCell::new(Some(store.snapshot_read_original().expect("composed original source")));
 let operation=AppOperationContext{
  app_instance_id:1,parent_document_id:"source".into(),operation_id:1,generation:store.generation(),
  canonical_base_revision:store.content_revision(),retained:mounted_laws::OriginalFixtureCaller::event_stock(),
  authoring_seed:"source".into(),
 };
 let mut caller=mounted_laws::OriginalFixtureCaller::admit().expect("original host caller");
 let carrier=caller.host_turn(|cx|ArtifactCommandSnapshotRead::borrow_original(&original,&operation,cx).map_err(Into::into)).unwrap();
 let expected=SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula{
  sheet_name:fixture["targetSheet"].as_str().unwrap().into(),range:"B2:B4".into(),value:"=1+2".into(),
 });
 let mut work=XlsxArrayCreationCommandWork::<XlsxEditor>::default();
 let maximum=fixture["maxTurns"].as_u64().unwrap();
 let wire=expected.encode_op().expect("canonical creation wire");
 let mut decoded=None;
 for _ in 0..maximum{
  caller.host_turn(|cx|{
   let mut grant=cx.retained_grant();grant.maximum_items=1;
   let demand=work.original_wire_demands(&wire,grant.maximum_copy_bytes)?.expect("native creation wire demand");
   grant.maximum_copy_bytes=demand.copy_bytes;
   grant.maximum_capacity_bytes=demand.capacity_bytes;
   grant.maximum_release_bytes=demand.release_bytes;
   cx.with_retained_loan(grant,|cx|{
    decoded=work.receive_original_wire(&wire,cx)?;
    Ok(())
   })
  }).expect("paid original wire decode");
  if decoded.is_some(){break;}
 }
 assert_eq!(decoded.as_ref(),Some(&expected));
 assert!(!work.retains_original_wire());
 let mut command=decoded.expect("original typed creation command");
 let interaction=InteractionState::default();
 let rows=work.extent(&command,&owner,&interaction,None).expect("creation preflight rows");
 assert_eq!(rows,semio_s_artifact_stdio_xlsx_base_commands::xlsx_native_edit_work_items("create-array-formula"));
 assert!(!caller.host_turn(|cx|work.receive_original_command(&mut command,cx)).expect("original command slot birth"));
 assert!(caller.host_turn(|cx|work.receive_original_command(&mut command,cx)).expect("original command transfer"));
 let config=NoConfig::default();
 let history=HistoryView::empty();
 let hover=InteractionHoverState::default();
 let input=ArtifactCommandInputs::<EditorApp<XlsxEditor>>{
  command:&command,snapshot:&owner,snapshot_owner:Some(&owner),snapshot_read:carrier,config:&config,
  history:&history,interaction:&interaction,hover:&hover,context:None,operation:&operation,
 };
 let mut emission=None;
 for _ in 0..maximum{
  let (step,copied)=caller.host_turn(|cx|{
   let mut grant=cx.retained_grant();grant.maximum_items=1;
   let demand=work.work_demands(&input,grant.maximum_copy_bytes)?;
   grant.maximum_copy_bytes=demand.copy_bytes;
   grant.maximum_capacity_bytes=demand.capacity_bytes;
   grant.maximum_release_bytes=demand.release_bytes;
   let before=cx.retained_progress().copied_items;
   let mut step=None;
   cx.with_retained_loan(grant,|cx|{
    step=Some(work.step(&input,cx)?);
    Ok(())
   })?;
   Ok((step.expect("composed command returned its step"),cx.retained_progress().copied_items-before))
  }).expect("composed retained command turn");
  assert!(copied<=1);
  match step{
   ArtifactCommandWorkStep::Pending{..}|ArtifactCommandWorkStep::Progress{..}=>{},
   ArtifactCommandWorkStep::Complete(emit)=>{emission=Some(emit);break;}
   _=>panic!("creation command returned an unexpected completion lane"),
  }
 }
 assert!(emission.is_some()&&original.borrow().is_none());
 let pages=&mut emission.as_mut().expect("composed emission").artifact_mutation_pages;
 assert_eq!(pages.as_ref().expect("original mutation pages").len(),1);
 let forward=pages.as_ref().unwrap().iter().next().unwrap();
 let footprint=ArtifactStoreOneItemFootprint::for_leaf::<XlsxSnapshot,XlsxMutation>(forward,0).work_items;
 assert_eq!(footprint,3);
 assert!(footprint<=rows);
 mounted_retire_array_pages(&mut caller,pages,maximum);
 let mut closed=false;
 for _ in 0..maximum{
  if caller.host_turn(|cx|cx.with_original_retirement(|cx|{
   let mut grant=cx.retained_grant();grant.maximum_items=1;
   grant.maximum_capacity_bytes=work.next_close_capacity_byte_demand(grant.maximum_copy_bytes)?;
   grant.maximum_copy_bytes=work.next_close_copy_byte_demand()?;
   grant.maximum_release_bytes=work.next_close_release_byte_demand()?;
   cx.with_retained_loan(grant,|cx|work.close_step(cx).map(|step|matches!(step,InteractiveJobCloseStep::Complete{..})))
  })).expect("composed original owner close"){
   closed=true;break;
  }
 }
 assert!(closed&&work.terminal_is_empty());
 assert_eq!(store.outstanding_snapshot_read_count(),reads);
 assert_eq!(store.generation(),operation.generation);
 assert_eq!(store.content_revision(),operation.canonical_base_revision);
 caller.retire_host().expect("composed original host retirement");
}

fn mounted_author_array(
 caller:&mut mounted_laws::OriginalFixtureCaller,numeric:&mut semio_s_artifact_stdio_xlsx_base_commands::array_preview::NumericPreview,
 read:&retained_source::OriginalWorksheetRead,owner:&std::sync::Arc<XlsxSnapshot>,
 publication:&mut semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::array_creation_publication::ArrayCreationPublication,
 formula:*const u8,maximum:u64,
){
 use retained_source::array_creation_transfer::ArrayCreationTransfer;
 use semio_os_kernel::os_store::one_item::ArtifactStoreOneItemFootprint;
 let denied=caller.host_turn(|cx|{
  let mut grant=cx.retained_grant();
  grant.maximum_copy_bytes=ArrayCreationTransfer::finish_demand().copy_bytes-1;
  cx.with_retained_loan(grant,|cx|publication.advance(numeric,read,1,cx))
 }).expect("denied creation transfer grant");
 assert!(!denied&&publication.pending_creation().is_none());
 assert!(!caller.host_turn(|cx|publication.advance(numeric,read,1,cx)).expect("original typed array mutation"));
 let (mutation,alias)=publication.pending_creation().expect("pending original array creation");
 let XlsxMutation::CreateArrayFormula(creation)=mutation else{panic!("missing original array creation");};
 assert_eq!(creation.formula,"1+2");
 assert_eq!(creation.formula.as_ptr(),formula);
 assert!(std::sync::Arc::ptr_eq(alias,owner));
 use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::{xlsx_apply_array_creation,xlsx_append_recalculated_caches};
 let post=xlsx_apply_array_creation(owner,creation).expect("materialized array oracle");
 let expected=xlsx_append_recalculated_caches(owner,post,vec![mutation.clone()]);
 let expected_work=expected.iter().map(|mutation|ArtifactStoreOneItemFootprint::for_leaf::<XlsxSnapshot,XlsxMutation>(mutation,0).work_items).sum::<usize>();
 let mutation_count=expected.len();
 let mutation_limit=mutation_count+1;
 let mut ready=false;
 for _ in 0..maximum{
  let (done,copied)=caller.host_turn(|cx|{
   let demand=publication.demand(mutation_limit)?;
   let mut grant=cx.retained_grant();grant.maximum_items=1;
   grant.maximum_copy_bytes=demand.copy_bytes;
   grant.maximum_capacity_bytes=demand.capacity_bytes;
   grant.maximum_release_bytes=demand.release_bytes;
   let before=cx.retained_progress().copied_items;
   let done=cx.with_retained_loan(grant,|cx|publication.advance(numeric,read,mutation_limit,cx))?;
   Ok((done,cx.retained_progress().copied_items-before))
  }).expect("paid original array publication row");
  assert!(copied<=1);
  if done{ready=true;break;}
 }
 assert!(ready&&publication.pending_creation().is_none());
 for recalculation in expected.iter().skip(1){
  let mut mutation=Some(recalculation.clone());
  for _ in 0..maximum{
   if caller.host_turn(|cx|{
    let demand=publication.demand(mutation_limit)?;
    let mut grant=cx.retained_grant();grant.maximum_items=1;
    grant.maximum_copy_bytes=demand.copy_bytes;
    grant.maximum_capacity_bytes=demand.capacity_bytes;
    grant.maximum_release_bytes=demand.release_bytes;
    cx.with_retained_loan(grant,|cx|publication.append_recalculation(read,&mut mutation,cx))
   }).expect("paid recalculation mutation append"){break;}
  }
  assert!(mutation.is_none());
 }
 assert!(!publication.is_complete());
 let sealed=caller.host_turn(|cx|{
  let mut grant=cx.retained_grant();grant.maximum_items=1;
  grant.maximum_copy_bytes=semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::array_creation_publication::ArrayCreationPublication::seal_demand().copy_bytes;
  cx.with_retained_loan(grant,|cx|publication.seal(read,mutation_count,cx))
 }).expect("paid recalculation completion");
 assert!(sealed&&publication.is_complete());
 assert_eq!(publication.declared_rows(),expected_work);
 let mut emitted=None;
 assert!(caller.host_turn(|cx|publication.finish(read,&mut emitted,cx)).expect("original grouped Store emission"));
 let pages=&mut emitted.as_mut().expect("grouped Store emission").artifact_mutation_pages;
 let stored=pages.as_ref().expect("grouped Store mutation pages");
 assert_eq!(stored.len(),mutation_count);
 assert!(stored.iter().eq(expected.iter()));
 mounted_retire_array_pages(caller,pages,maximum);
 let mut closed=false;
 for _ in 0..maximum{
  if caller.host_turn(|cx|cx.with_original_retirement(|cx|publication.close(read,cx))).expect("retire original workbook alias"){
   closed=true;break;
  }
 }
 assert!(closed);
}

fn mounted_retire_array_pages(
 caller:&mut mounted_laws::OriginalFixtureCaller,
 pages:&mut Option<semio_os_kernel::os_store::one_item_publication::ArtifactMutationPages<XlsxMutation>>,
 maximum:u64,
){
 use semio_framework_value::{ErasedSnapshotRetirement,RetainedWorkOutcome,RetainedWorkPoll};
 use semio_os_kernel::os_store::snapshot_read::{artifact_retirement_admit_owned,artifact_retirement_box_close_step,artifact_retirement_box_demands,artifact_retirement_owned_birth_demands};
 use semio_plugin::retained_command::__job::close_original_source_effect_step;
 let mut page_close:Option<Box<dyn ErasedSnapshotRetirement>>=None;
 for _ in 0..maximum{
  if pages.is_none()&&page_close.is_none(){break;}
  caller.host_turn(|cx|cx.with_original_retirement(|cx|{
   let copy=cx.retained_grant().maximum_copy_bytes;
   let demand=if let Some(close)=page_close.as_ref(){artifact_retirement_box_demands(close,copy)?}
    else{artifact_retirement_owned_birth_demands(pages)?};
   close_original_source_effect_step(cx,demand,|effect|{
    if page_close.is_some(){return artifact_retirement_box_close_step(&mut page_close,copy,effect);}
    let turn=artifact_retirement_admit_owned(pages,&mut page_close,effect);
    RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work})
   })
  })).expect("retire transferred Store mutation pages");
 }
 assert!(pages.is_none()&&page_close.is_none());

}

fn mounted_anchor_revision(
 caller:&mut mounted_laws::OriginalFixtureCaller, worker:&mut semio_s_artifact_stdio_xlsx_base_commands::worksheet_work::ArrayWorksheetWork,
 staging:&mut retained_source::anchor_original::OriginalAnchorStaging, target:&mut Option<retained_source::insertion_revision::InsertionRevisionTarget>,
 carrier:&ArtifactCommandSnapshotRead<'_,XlsxSnapshot>, owner:&std::sync::Arc<XlsxSnapshot>, expected_revision:&str,
 numeric:&semio_s_artifact_stdio_xlsx_base_commands::array_preview::NumericPreview,
 publication:&mut semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::array_creation_publication::ArrayCreationPublication,
 maximum:u64, cancel_at:Option<u64>,
){
 use semio_s_artifact_stdio_xlsx_base_reference_work::array_anchor_revision::{ArrayAnchorRevision,ArrayAnchorRevisionStep};
 let generation=carrier.operation.generation;
 let revision=carrier.operation.canonical_base_revision;
 let first_node=std::ptr::from_ref(staging.staged_node().unwrap()) as usize;
 let lease=worker.original_read().expect("worksheet revision source").lease();
 let mut work=ArrayAnchorRevision::default();
 let denied=caller.host_turn(|cx|{
  let mut grant=cx.retained_grant();grant.maximum_copy_bytes=0;
  cx.with_retained_loan(grant,|cx|work.advance(worker,target,staging,carrier,owner,cx))
 }).expect("denied insertion revision admission");
 assert_eq!(denied,ArrayAnchorRevisionStep::Pending);
 assert!(worker.original_read().is_some());
 let mut proved=false;
 for _ in 0..cancel_at.unwrap_or(maximum){
  let (done,copied)=caller.host_turn(|cx|{
   let demand=work.demand()?;
   let mut grant=cx.retained_grant();grant.maximum_items=1;
   grant.maximum_copy_bytes=demand.copy_bytes;
   grant.maximum_capacity_bytes=demand.capacity_bytes;
   grant.maximum_release_bytes=demand.release_bytes;
   let before=cx.retained_progress().copied_items;
   let done=cx.with_retained_loan(grant,|cx|work.advance(worker,target,staging,carrier,owner,cx))?;
   Ok((done,cx.retained_progress().copied_items-before))
  }).expect("bounded insertion revision");
  assert!(copied<=1);
  assert_ne!(done,ArrayAnchorRevisionStep::CloseRequired);
  if done==ArrayAnchorRevisionStep::Proved{proved=true;break;}
 }
 if cancel_at.is_none(){
  assert!(proved&&worker.original_read().is_none()&&target.is_none());
  assert!(staging.close_demand().is_err());
  let returned=work.proof().expect("proved insertion result");
  assert!(caller.host_turn(|cx|{
   let (digest,node,_)=returned.authenticate(generation,revision,owner,cx)?;
   assert_eq!(digest.revision(),expected_revision);
   Ok(std::ptr::from_ref(node) as usize==first_node)
  }).expect("actual revision proof owns original boxed node"));
  assert!(caller.host_turn(|cx|publication.capture(numeric,returned,generation,revision,owner,cx))
   .expect("retain authenticated creation revision"));
 }else{
  assert!(!proved&&work.proof().is_none()&&!publication.has_proof());
 }
 let mut retired=false;
 for _ in 0..maximum{
  let (done,copied)=caller.host_turn(|cx|cx.with_original_retirement(|cx|{
   let demand=work.close_demand()?;
   let mut grant=cx.retained_grant();grant.maximum_items=1;
   grant.maximum_copy_bytes=demand.copy_bytes;
   grant.maximum_capacity_bytes=demand.capacity_bytes;
   grant.maximum_release_bytes=demand.release_bytes;
   let before=cx.retained_progress().copied_items;
   let done=cx.with_retained_loan(grant,|cx|work.close(worker,target,staging,cx))?;
   Ok((done,cx.retained_progress().copied_items-before))
  })).expect("bounded revision retirement");
  assert!(copied<=1);
  if done{retired=true;break;}
 }
 assert!(retired&&work.proof().is_none()&&target.is_some());
 let read=worker.original_read().expect("restored worksheet read");
 assert_eq!(read.lease(),lease);
 assert_eq!(std::ptr::from_ref(staging.staged_node().unwrap()) as usize,first_node);
}

async fn mounted_worksheet_source_case(complete:bool){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
 let mut app=mounted_xlsx().await;mounted_load_workbook(&mut app,&fixture).await;
 let MountedXlsx(mounted,_scope)=&mut app;
 let mut caller=mounted_laws::OriginalFixtureCaller::admit().expect("original host caller");
 let store=&mounted.stores.store;
 let generation=store.generation();let revision=store.content_revision();
 let owner=store.snapshot_root();let outstanding=store.outstanding_snapshot_read_count();
 let issued=store.snapshot_read_original().expect("mounted source");
 let lease=issued.lease_identity().expect("original issuer lease");
 let original=RefCell::new(Some(issued));
 let operation=AppOperationContext{app_instance_id:1,parent_document_id:"source".into(),operation_id:1,generation,canonical_base_revision:revision,retained:mounted_laws::OriginalFixtureCaller::event_stock(),authoring_seed:"source".into()};
 let source=caller.host_turn(|cx|ArtifactCommandSnapshotRead::borrow_original(&original,&operation,cx).map_err(Into::into)).expect("original turn binding");
 let mut abandoned=retained_source::WorksheetReadCapture::default();
 assert!(caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|abandoned.prepare(&source,generation,revision,&owner,cx))}).expect("paid abandoned preparation"));
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|abandoned.cancel(cx))})).expect("paid credit cancellation"));
 assert!(original.borrow().is_some());
 use semio_s_artifact_stdio_xlsx_base_commands::lookup::ingress::{ArrayWorksheetIngress, ArrayWorksheetIngressStep, WorksheetLookupOwners};
 let sheet=fixture["targetSheet"].as_str().unwrap();
 let mut command=semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(
  semio_s_artifact_stdio_xlsx_base_commands::XlsxEditorCommand::CreateArrayFormula{sheet_name:sheet.into(),range:"B2:B4".into(),value:"=1+2".into()}
 );
 let mut ingress=ArrayWorksheetIngress::default();
 let mut owners=WorksheetLookupOwners::default();
 assert!(!caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|ingress.receive(&mut command,cx))}).expect("paid input custody birth"));
 assert!(caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|ingress.receive(&mut command,cx))}).expect("paid original fields"));
 let mut ready=false;
 for _ in 0..fixture["maxTurns"].as_u64().unwrap(){
  let status=caller.host_turn(|cx|{
   let mut grant=cx.retained_grant();grant.maximum_items=1;
   let demand=ingress.demand(&owners,grant.maximum_copy_bytes)?;
   assert!(grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes);
   cx.with_retained_loan(grant,|cx|ingress.advance(&source,&owner,&mut owners,cx))
  }).expect("paid array/Store ingress");
  match status{
   ArrayWorksheetIngressStep::Ready=>{ready=true;break;}
   ArrayWorksheetIngressStep::Progress | ArrayWorksheetIngressStep::Waiting=>{},
   _=>panic!("valid array input rejected"),
  }
 }
 assert!(ready&&original.borrow().is_none());
 let held=owners.read.as_ref().expect("original source");
 assert_eq!(held.lease(),Some(lease));
 assert!(held.matches(generation,revision,&owner));assert!(!held.matches(generation+1,revision,&owner));
 assert!(std::ptr::eq(held.snapshot(),owner.as_ref()));assert_eq!(store.outstanding_snapshot_read_count(),outstanding+1);
 assert!(caller.host_turn(|cx|Ok(held.matches_turn(cx))).expect("original source binding"));
 let mut authority=None;
 assert!(caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|retained_source::revision::WorksheetRevisionAuthority::receive(held,generation,revision,&owner,&mut authority,cx))}).expect("paid revision authority"));
 assert_eq!(authority.as_ref().unwrap().lease(),lease);
 let mut discovery=WorksheetDiscoveryWork::default();
 let mut saw_revision=false;let mut scratch_bytes=0;
 let (mut waiting,mut progress,mut traversal)=(0,0,0);
 for _ in 0..fixture["maxTurns"].as_u64().unwrap(){
  let (step,reserved)=caller.host_turn(|cx|{
   let mut grant=cx.retained_grant();grant.maximum_items=1;
   let before=cx.retained_progress().retained_capacity_bytes;
   let demand=discovery.demand(&ingress,&owners)?;
   assert!(grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes);
   let step=cx.with_retained_loan(grant,|cx|discovery.advance(&ingress,&mut owners,&owner,cx))?;
   Ok((step,cx.retained_progress().retained_capacity_bytes-before))
  }).expect("paid worksheet discovery");
  scratch_bytes+=reserved;
  match step{
   WorksheetDiscoveryStep::Revision=>{saw_revision=true;break;}
   WorksheetDiscoveryStep::Waiting=>waiting+=1,
    WorksheetDiscoveryStep::Progress=>progress+=1,
    WorksheetDiscoveryStep::Traversal=>traversal+=1,
   WorksheetDiscoveryStep::Refused(reason)=>panic!("worksheet lookup refused: {reason}"),
   WorksheetDiscoveryStep::Complete=>panic!("worksheet did not expose a revision frontier"),
  }
 }
 assert!(saw_revision&&scratch_bytes>0&&discovery.revision_pending(),
  "worksheet discovery failed to reach revision: {waiting} waiting, {progress} progress, {traversal} traversal, {scratch_bytes} scratch bytes, revision pending {}",discovery.revision_pending());
 assert!(!discovery.terminal_is_empty());
 assert!(caller.host_turn(|cx|discovery.acknowledge_revision(&ingress,&owners,&owner,cx)).is_err());
 if complete{
  let maximum=fixture["maxTurns"].as_u64().unwrap();
  let first_cursor=std::ptr::from_ref(owners.cursor.as_deref().unwrap());
  let mut address_ready=false;
  for _ in 0..2 {
   use retained_source::session::WorksheetRevisionSession;
   let mut session=None;
   assert!(caller.host_turn(|cx|{
    let mut grant=cx.retained_grant();grant.maximum_items=1;
    cx.with_retained_loan(grant,|cx|WorksheetRevisionSession::receive(owners.read.as_ref().unwrap(),&mut session,cx))
   }).expect("paid worksheet revision session birth"));
   let mut result=None;
   let mut returned=false;
   for _ in 0..maximum {
    let done=caller.host_turn(|cx|{
     let session=session.as_mut().expect("paid session");
     let (demand,retirement)=session.demand(&mut owners.cursor,&mut owners.read)?;
     let mut grant=cx.retained_grant();grant.maximum_items=1;
     assert!(grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes);
     cx.with_retained_loan(grant,|cx|{
      let mut advance=|cx:&mut semio_plugin::retained_command::__job::StepContext<'_>|session.advance(&mut owners.cursor,&mut owners.read,&mut result,generation,revision,&owner,cx);
      if retirement{cx.with_original_retirement(advance)}else{advance(cx)}
     })
    }).expect("paid worksheet revision session");
    if done{returned=true;break;}
   }
   assert!(returned&&result==Some(Ok(())));
   assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|{
    let mut grant=cx.retained_grant();grant.maximum_items=1;
    cx.with_retained_loan(grant,|cx|WorksheetRevisionSession::retire(&mut session,&owners.cursor,&owners.read,cx))
   })).expect("paid completed session retirement"));
   assert_eq!(std::ptr::from_ref(owners.cursor.as_deref().unwrap()),first_cursor);
   assert_eq!(owners.read.as_ref().unwrap().lease(),Some(lease));
   assert!(caller.host_turn(|cx|{
    let mut grant=cx.retained_grant();grant.maximum_items=1;
    cx.with_retained_loan(grant,|cx|discovery.acknowledge_revision(&ingress,&owners,&owner,cx))
   }).expect("paid successful revision acknowledgement"));
   for _ in 0..maximum {
    let step=caller.host_turn(|cx|{
     let mut grant=cx.retained_grant();grant.maximum_items=1;
     cx.with_retained_loan(grant,|cx|discovery.advance(&ingress,&mut owners,&owner,cx))
    }).expect("resumed paid worksheet discovery");
    match step {
     WorksheetDiscoveryStep::Complete=>{address_ready=true;break;}
     WorksheetDiscoveryStep::Revision=>break,
     WorksheetDiscoveryStep::Progress | WorksheetDiscoveryStep::Waiting | WorksheetDiscoveryStep::Traversal=>{},
     WorksheetDiscoveryStep::Refused(reason)=>panic!("worksheet lookup refused: {reason}"),
    }
   }
   if address_ready{break;}
   assert!(discovery.revision_pending());
  }
  assert!(address_ready);
  let held=owners.read.as_ref().unwrap();
  assert!(caller.host_turn(|cx|{
   let authority=discovery.preview_input(held,cx)?;
   Ok(authority.as_ref().is_some_and(|authority|authority.matches_snapshot(&owner)))
  }).expect("original Store address authority"));
 }else{
 let held=owners.read.as_ref().expect("original source through discovery");
 let cursor=owners.cursor.as_ref().expect("same original worksheet cursor");
 let cursor_address=std::ptr::from_ref(cursor.as_ref());
 assert!(cursor.revision_target(&owner).unwrap().is_some());
 let mut pending=None;
 assert!(caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|authority.as_ref().unwrap().pending(cursor,generation,revision,&owner,&mut pending,cx))}).expect("paid revision scheduling"));
 assert_eq!(pending,Some(true));

 let mut control_birth=None;
 assert!(caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|retained_source::control::ControlBirth::receive(held,&mut control_birth,cx))}).expect("paid control owner"));
 let mut control_birth=control_birth.unwrap();let mut control_ready=false;
 for _ in 0..fixture["maxTurns"].as_u64().unwrap(){
  if caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|control_birth.step(held,cx))}).expect("paid control birth"){control_ready=true;break;}
 }
 assert!(control_ready);let mut control=None;
 assert!(caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|control_birth.take_output(held,cx,&mut control))}).expect("paid control output"));
 let mut future_control=None;
 assert!(caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|retained_source::control::clone_control(&control_birth,held,control.as_ref().unwrap(),&mut future_control,cx))}).expect("paid control alias"));
 let mut future_birth=retained_source::future_birth::WorksheetFutureBirth::default();
 let mut allocated=false;
 for _ in 0..fixture["maxTurns"].as_u64().unwrap(){
  if caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|future_birth.allocate(&mut owners.cursor,&mut owners.read,&mut future_control,generation,revision,&owner,cx))}).expect("paid future storage"){allocated=true;break;}
 }
 assert!(allocated&&owners.cursor.is_some()&&owners.read.is_some()&&future_control.is_some());
 let mut initialized=false;
 for _ in 0..fixture["maxTurns"].as_u64().unwrap(){
  if caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|future_birth.publish(&mut owners.cursor,&mut owners.read,&mut future_control,generation,revision,&owner,cx))}).expect("paid future publication"){initialized=true;break;}
 }
 assert!(initialized&&owners.cursor.is_none()&&owners.read.is_none()&&future_control.is_none());
 let mut candidate=None;
 assert!(caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|future_birth.take_output_for_close(&mut candidate,cx))}).is_err());
 assert!(candidate.is_none());
 assert!(!caller.host_turn(|cx|cx.with_original_retirement(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=0;cx.with_retained_loan(grant,|cx|future_birth.take_output_for_close(&mut candidate,cx))})).expect("denied future candidate"));
 assert!(candidate.is_none());
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|future_birth.take_output_for_close(&mut candidate,cx))})).expect("paid future candidate during retirement"));
 let mut driver=None;
 assert!(caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|retained_source::revision::WorksheetRevisionDriver::receive_for_close(&mut candidate,&mut control,&mut authority,&mut driver,cx))}).is_err());
 assert!(candidate.is_some()&&control.is_some()&&authority.is_some()&&driver.is_none());
 assert!(!caller.host_turn(|cx|cx.with_original_retirement(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=0;cx.with_retained_loan(grant,|cx|retained_source::revision::WorksheetRevisionDriver::receive_for_close(&mut candidate,&mut control,&mut authority,&mut driver,cx))})).expect("denied revision driver"));
 assert!(candidate.is_some()&&control.is_some()&&authority.is_some()&&driver.is_none());
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|retained_source::revision::WorksheetRevisionDriver::receive_for_close(&mut candidate,&mut control,&mut authority,&mut driver,cx))})).expect("paid revision driver during retirement"));
 let mut driver=driver.unwrap();let mut returned=None;let mut closing_revision=false;
 for turn_number in 0..fixture["maxTurns"].as_u64().unwrap(){
  if turn_number==4{
   assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|driver.begin_close(cx))})).expect("paid revision cancellation"));
   closing_revision=true;
  }
  let status=caller.host_turn(|cx|{
   let mut grant=cx.retained_grant();grant.maximum_items=1;
   let demand=driver.demand()?;
   assert!(grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes);
   if closing_revision{cx.with_original_retirement(|cx|cx.with_retained_loan(grant,|cx|driver.step(generation,revision,&owner,&mut returned,cx)))}
   else{cx.with_retained_loan(grant,|cx|driver.step(generation,revision,&owner,&mut returned,cx))}
  }).expect("paid revision poll");
  match status{
   retained_source::revision::WorksheetRevisionStep::Complete=>break,
   retained_source::revision::WorksheetRevisionStep::Waiting|retained_source::revision::WorksheetRevisionStep::Progress=>{},
   retained_source::revision::WorksheetRevisionStep::CloseRequired=>panic!("current revision source unexpectedly changed"),
  }
 }
 let mut revision_owners=None;
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|driver.take_parts(&returned,&mut revision_owners,cx))})).expect("paid revision owner return"));
 let (cursor,held,returned_control,outcome)=returned.expect("retained source returns original owners");
 assert!(outcome.is_err());assert_eq!(std::ptr::from_ref(cursor.as_ref()),cursor_address);
 assert_eq!(held.lease(),Some(lease));assert!(held.matches(generation,revision,&owner));
 let mut revision_owners=revision_owners.unwrap();
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|revision_owners.close_future(cx))})).expect("paid future release"));
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|revision_owners.take_control(&mut control,cx))})).expect("paid driver control return"));
 assert!(revision_owners.is_empty());future_control=Some(returned_control);
 let mut control_close=None;
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|retained_source::control::ControlClose::receive(&mut control_birth,&held,&mut control,&mut future_control,&mut control_close,cx))})).expect("paid control close owner"));
 let mut control_close=control_close.unwrap();let mut control_closed=false;
 for _ in 0..fixture["maxTurns"].as_u64().unwrap(){
  if caller.host_turn(|cx|cx.with_original_retirement(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|control_close.step(cx))})).expect("paid control close"){control_closed=true;break;}
 }
 assert!(control_closed);
 owners.cursor=Some(cursor);
 owners.read=Some(held);
 assert!(caller.host_turn(|cx|discovery.acknowledge_revision(&ingress,&owners,&owner,cx)).is_err());
 }
 for _ in 0..fixture["maxTurns"].as_u64().unwrap(){
  if discovery.terminal_is_empty(){break;}
  caller.host_turn(|cx|cx.with_original_retirement(|cx|{
   let mut grant=cx.retained_grant();grant.maximum_items=1;
   let demand=discovery.close_demand(&ingress,&owners,grant.maximum_copy_bytes)?;
   assert!(demand.depth>0);
   cx.with_retained_loan(grant,|cx|discovery.close_step(&ingress,&owners,cx))
  })).expect("paid discovery outcome retirement");
 }
 assert!(discovery.terminal_is_empty());
 for _ in 0..fixture["maxTurns"].as_u64().unwrap(){
  if ingress.terminal_is_empty(&owners){break;}
  caller.host_turn(|cx|cx.with_original_retirement(|cx|{
   let demand=ingress.close_demand(&owners,cx.retained_grant().maximum_copy_bytes)?;
   assert!(demand.depth>0);
   ingress.close_step(&mut owners,cx)
  })).expect("paid ingress close");
 }
 assert!(ingress.terminal_is_empty(&owners));
 assert_eq!(store.outstanding_snapshot_read_count(),outstanding);
 use calamine::Reader;
 let bytes=XlsxEditor::encode_natural_file(&owner).unwrap();
 let mut oracle:calamine::Xlsx<_>=calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
 assert!(oracle.worksheet_range(sheet).unwrap().is_empty());
 caller.retire_host().expect("original host retirement");
}

#[semio_framework_async_macros::async_test]
async fn singleton_reference_cache_is_source_bound_and_retired() {
 singleton_reference_cache_case(None, false).await;
 for cut in [0, 2, 10, u64::MAX] { singleton_reference_cache_case(Some(cut), false).await; }
 singleton_reference_cache_case(None, true).await;
}

async fn singleton_reference_cache_case(cancel_at: Option<u64>, iso: bool) {
 use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
 use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
 use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address;
 use semio_s_artifact_stdio_xlsx_base_commands::{XlsxEditorCommand,array_preview::{ArrayVacancyScan,NumericPreview},retained_source::preview_close::ArrayPreviewRetirement,worksheet_work::{ArrayWorksheetStep,ArrayWorksheetWork}};
 use semio_s_artifact_stdio_xlsx_base_reference_work::singleton_cache_work::{SingletonCacheStep,SingletonCacheWork};
 use semio_s_artifact_stdio_xlsx_base_worksheet_source::workbook_epoch_owned::{OwnedWorkbookEpoch,OwnedWorkbookEpochStep};
 use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
 use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
 use semio_framework_value::{ErasedSnapshotRetirement,RetainedWorkOutcome,RetainedWorkPoll};
 use semio_os_kernel::os_store::snapshot_read::{artifact_retirement_admit_owned,artifact_retirement_box_close_step,artifact_retirement_box_demands,artifact_retirement_owned_birth_demands};
 use semio_plugin::retained_command::__job::close_original_source_effect_step;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
 let mut app=mounted_xlsx().await;
 mounted_load_workbook_with(&mut app,&fixture,|snapshot|{
  let address=cell_address::xlsx_worksheet_address(snapshot,fixture["targetSheet"].as_str().unwrap()).unwrap();
  let root=snapshot.xml_part_mut(&address.part_path).unwrap().document.root.as_mut().unwrap();
  let XmlNode::Element{children,..}=root else{panic!("worksheet root")};
  let XmlNode::Element{children:rows,..}=&mut children[address.node_path[0]] else{panic!("sheetData")};
  rows.push(xml_document_from_text(if iso { "<row r=\"2\"><c r=\"A2\" t=\"d\"><v>2025-03-04</v></c></row>" } else { "<row r=\"2\"><c r=\"A2\"><v>2</v></c></row>" }).unwrap().root.unwrap());
 }).await;
 let store=&app.0.stores.store;
 let owner=store.snapshot_root();let generation=store.generation();let revision=store.content_revision();let outstanding=store.outstanding_snapshot_read_count();
 let original=RefCell::new(Some(store.snapshot_read_original().unwrap()));
 let operation=AppOperationContext{app_instance_id:1,parent_document_id:"source".into(),operation_id:1,generation,canonical_base_revision:revision,retained:mounted_laws::OriginalFixtureCaller::event_stock(),authoring_seed:"source".into()};
 let mut caller=mounted_laws::OriginalFixtureCaller::admit().unwrap();
 let carrier=caller.host_turn(|cx|ArtifactCommandSnapshotRead::borrow_original(&original,&operation,cx).map_err(Into::into)).unwrap();
 let mut command=SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula{sheet_name:fixture["targetSheet"].as_str().unwrap().into(),range:"B2".into(),value:"=A2".into()});
 let mut worker=ArrayWorksheetWork::default();let mut preview=None;let mut numeric=None;let mut vacancy=ArrayVacancyScan::default();
 for _ in 0..2 { caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|worker.receive(&mut command,cx))}).unwrap(); }
 let max=fixture["maxTurns"].as_u64().unwrap();
 for _ in 0..max {
  let step=caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|worker.advance(&carrier,&owner,&mut preview,cx))}).unwrap();
  if step==ArrayWorksheetStep::PreviewReady{break}
 }
 assert!(preview.is_some());
 for _ in 0..max {
  let done=caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;cx.with_retained_loan(grant,|cx|worker.advance_numeric_preview(&carrier,&owner,&mut preview,&mut numeric,&mut vacancy,cx))}).unwrap();
  if done{break}
 }
 let read=worker.original_read().unwrap();let mut numeric_box=Box::new(numeric.take().unwrap());
 let mut source=None;
 if iso {
  assert!(caller.host_turn(|cx|OwnedWorkbookEpoch::receive(read,generation,revision,&owner,&mut source,cx)).unwrap());
  for _ in 0..max { if caller.host_turn(|cx|source.as_mut().unwrap().advance(read,&owner,cx)).unwrap()==OwnedWorkbookEpochStep::Ready{break} }
  assert!(caller.host_turn(|cx|source.as_ref().unwrap().epoch(read,&owner,cx).map_err(Into::into)).unwrap().is_some());
 }
 let mut work=SingletonCacheWork::default();let mut cache=None;let mut ready=false;
 let denied=caller.host_turn(|cx|{let mut grant=cx.retained_grant();grant.maximum_items=1;grant.maximum_copy_bytes=0;cx.with_retained_loan(grant,|cx|work.advance(read,generation,revision,&owner,&numeric_box,&mut cache,cx))}).unwrap();
 assert_eq!(denied,SingletonCacheStep::Pending);
 for _ in 0..cancel_at.unwrap_or(max).min(max) {
  let moved=*numeric_box;
  let step=caller.host_turn(|cx|{
   let mut grant=cx.retained_grant();grant.maximum_items=1;
   let demand=work.demand()?;grant.maximum_copy_bytes=demand.copy_bytes;grant.maximum_capacity_bytes=demand.capacity_bytes;grant.maximum_release_bytes=demand.release_bytes;
   cx.with_retained_loan(grant,|cx|match source.as_ref(){Some(source)=>work.advance_with_owned_epoch(read,generation,revision,&owner,&moved,source,&mut cache,cx),None=>work.advance(read,generation,revision,&owner,&moved,&mut cache,cx)})
  }).unwrap();
  numeric_box=Box::new(moved);
  if step==SingletonCacheStep::Ready{ready=true;break}
  assert_eq!(step,SingletonCacheStep::Pending);
  if cancel_at==Some(u64::MAX)&&work.has_pending_cache_storage(){break}
 }
 if cancel_at.is_none() {
  assert!(ready&&work.destination().is_some());
  assert_eq!(cache.as_ref().unwrap().as_ref().unwrap().as_slice(),&[XlsxCellValue::Number(if iso {45720.0}else{2.0})]);
 } else { assert!(!ready&&cache.is_none()); if cancel_at==Some(u64::MAX){assert!(work.has_pending_cache_storage());} }
 let mut retirement:Option<Box<dyn ErasedSnapshotRetirement>>=None;
 for _ in 0..max {
  if cache.is_none()&&retirement.is_none(){break}
  caller.host_turn(|cx|cx.with_original_retirement(|cx|{
   let copy=cx.retained_grant().maximum_copy_bytes;
   let demand=if let Some(active)=retirement.as_ref(){artifact_retirement_box_demands(active,copy)?}else{artifact_retirement_owned_birth_demands(&cache)?};
   close_original_source_effect_step(cx,demand,|effect|{
    if retirement.is_some(){return artifact_retirement_box_close_step(&mut retirement,copy,effect)}
    let turn=artifact_retirement_admit_owned(&mut cache,&mut retirement,effect);
    RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work})
   })
  })).unwrap();
 }
 assert!(cache.is_none()&&retirement.is_none());
 for _ in 0..max {
  if work.is_empty(){break}
  caller.host_turn(|cx|cx.with_original_retirement(|cx|{
   let mut grant=cx.retained_grant();grant.maximum_items=1;let demand=work.close_demand()?;
   grant.maximum_copy_bytes=demand.copy_bytes;grant.maximum_capacity_bytes=demand.capacity_bytes;grant.maximum_release_bytes=demand.release_bytes;
   cx.with_retained_loan(grant,|cx|work.close(read,cx).map(|_|()))
  })).unwrap();
 }
 assert!(work.is_empty());drop(work);
 if source.is_some(){assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|OwnedWorkbookEpoch::close(&mut source,read,cx))).unwrap());}
 numeric=Some(*numeric_box);
 let numeric=numeric.as_mut().unwrap();
 for _ in 0..max {if caller.host_turn(|cx|cx.with_original_retirement(|cx|numeric.close_preview_step(read,cx))).unwrap(){break}}
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|numeric.return_preview(read,&mut preview,cx))).unwrap());
 let mut close=None;
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|ArrayPreviewRetirement::receive(read,&mut preview,&mut close,cx))).unwrap());
 for _ in 0..max {
  let retirement=close.as_mut().unwrap();if retirement.is_empty(){break}
  caller.host_turn(|cx|cx.with_original_retirement(|cx|retirement.close_step(read,cx).map(|_|()))).unwrap();
 }
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|ArrayPreviewRetirement::retire(&mut close,read,cx))).unwrap());
 for _ in 0..max {if worker.terminal_is_empty(){break}caller.host_turn(|cx|cx.with_original_retirement(|cx|worker.close_step(cx).map(|_|()))).unwrap();}
 assert!(worker.terminal_is_empty());
 assert_eq!(store.outstanding_snapshot_read_count(),outstanding);
 assert_eq!((store.generation(),store.content_revision()),(generation,revision));
 caller.retire_host().unwrap();
}
