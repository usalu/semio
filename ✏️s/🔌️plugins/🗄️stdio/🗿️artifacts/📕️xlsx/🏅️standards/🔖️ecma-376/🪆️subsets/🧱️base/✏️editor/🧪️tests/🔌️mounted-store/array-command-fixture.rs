//! 🧪 Shared mounted array command and original insertion proof fixture.
use super::*;
use semio_plugin::{AppOperationContext,retained_command::ArtifactCommandSnapshotRead};
use std::cell::RefCell;
use semio_s_artifact_stdio_xlsx_base_commands::retained_source;

pub(super) async fn mounted_worksheet_command_owner(finish:bool,author:bool,cancel_at:Option<u64>,revision_cancel_at:Option<u64>,verify_owned:bool){
 mounted_worksheet_command_owner_with_loan(finish,author,cancel_at,revision_cancel_at,verify_owned,false).await;
}

pub(super) type RosterLaw = fn(&mut mounted_laws::OriginalFixtureCaller, &retained_source::insertion_revision::InsertionRevisionOutput, &std::sync::Arc<XlsxSnapshot>, u64, [u8;32], u64);

pub(super) async fn mounted_worksheet_command_owner_with_loan(finish:bool,author:bool,cancel_at:Option<u64>,revision_cancel_at:Option<u64>,verify_owned:bool,verify_loan:bool){
 mounted_worksheet_command_owner_impl(finish,author,cancel_at,revision_cancel_at,verify_owned,verify_loan,None).await;
}

pub(super) async fn mounted_roster_law(law:RosterLaw){
 mounted_worksheet_command_owner_impl(true,false,None,None,false,false,Some(law)).await;
}

async fn mounted_worksheet_command_owner_impl(finish:bool,author:bool,cancel_at:Option<u64>,revision_cancel_at:Option<u64>,verify_owned:bool,verify_loan:bool,roster_law:Option<RosterLaw>){
 use semio_s_artifact_stdio_xlsx_base_commands::{
  XlsxEditorCommand, array_preview::{ArrayVacancyScan, NumericPreview}, retained_source::preview_close::ArrayPreviewRetirement,
  worksheet_work::{ArrayWorksheetStep, ArrayWorksheetWork},
 };
 use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
 let mut fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
 let roster_case:serde_json::Value=serde_json::from_str(include_str!("../../🧮️workbook-formulas/🧪️tests/workbook-roster-owner.json")).unwrap();
 let roster_case=&roster_case["cases"][2];
 if roster_law.is_some(){let count=roster_case["sheets"].as_array().unwrap().len();fixture["sheetCount"]=count.into();fixture["targetSheet"]=format!("Sheet {}",count-1).into();}
 let mut app=mounted_xlsx().await;
  if roster_law.is_some(){mounted_load_workbook_with(&mut app,&fixture,|snapshot|{install_mounted_row(snapshot,"Sheet 0","<row r=\"1\"><c r=\"A1\"><v>2</v></c><c r=\"B1\" t=\"d\"><v>2025-03-04</v></c></row>");let sheet=format!("Sheet {}",roster_case["formula"].as_u64().unwrap());install_mounted_row(snapshot,&sheet,"<row r=\"1\"><c r=\"A1\"><f>1+1</f><v>2</v></c></row>");}).await;}else if verify_owned{mounted_load_workbook_with(&mut app,&fixture,|snapshot|install_mounted_row(snapshot,"Sheet 0","<row r=\"1\"><c r=\"A1\"><v>2</v></c></row>")).await;}else{mounted_load_workbook(&mut app,&fixture).await;}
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
  let mut loan_checked=false;
  for _ in 0..cancel_at.unwrap_or(maximum){
   if verify_loan&&!loan_checked&&numeric.has_anchor_assembly()&&numeric.has_anchor_formula(){
    let foreign=std::sync::Arc::new(owner.as_ref().clone());
    assert!(caller.host_turn(|cx|numeric.anchor_assembly(read,generation,revision,&foreign,cx).map(|_|())).is_err());
    let mut input=None;
    assert!(!caller.host_turn(|cx|{
     let mut loan=numeric.anchor_assembly(read,generation,revision,&owner,cx)?;
     let mut grant=cx.retained_grant();grant.maximum_items=0;
     cx.with_retained_loan(grant,|cx|loan.begin_input(&mut input,cx))
    }).expect("denied original assembly input"));
    assert!(input.is_none());
    loan_checked=true;
   }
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
  assert!(!verify_loan||loan_checked,"original anchor loan was not exercised");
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
   mounted_anchor_revision(&mut caller,&mut worker,staging,target,&carrier,&owner,&expected_revision,numeric,&mut publication,maximum,revision_cancel_at,verify_owned,roster_law,store);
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

pub(super) fn mounted_retire_array_pages(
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
 maximum:u64, cancel_at:Option<u64>, verify_owned:bool, roster_law:Option<RosterLaw>, store:&store::os_store::ArtifactStore<XlsxSnapshot,XlsxMutation>,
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
  if verify_owned{verify_owned_with_foreign_read(caller,store,returned,carrier,owner,generation,revision,maximum);}
  if let Some(law)=roster_law{law(caller,returned,owner,generation,revision,maximum);}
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

fn verify_owned_with_foreign_read(
 caller:&mut mounted_laws::OriginalFixtureCaller, store:&store::os_store::ArtifactStore<XlsxSnapshot,XlsxMutation>,
 proof:&retained_source::insertion_revision::InsertionRevisionOutput, carrier:&ArtifactCommandSnapshotRead<'_,XlsxSnapshot>,
 owner:&std::sync::Arc<XlsxSnapshot>, generation:u64, revision:[u8;32], maximum:u64,
){
 let issued=RefCell::new(Some(store.snapshot_read_original().expect("second real Store read")));
 let other=caller.host_turn(|cx|ArtifactCommandSnapshotRead::borrow_original(&issued,carrier.operation,cx).map_err(Into::into)).unwrap();
 let mut capture=retained_source::WorksheetReadCapture::default();
 let mut read=None;
 for _ in 0..maximum{if caller.host_turn(|cx|capture.prepare(&other,generation,revision,owner,cx)).unwrap(){break}}
 assert!(capture.prepared());
 for _ in 0..maximum{if caller.host_turn(|cx|capture.take(&other,generation,revision,owner,&mut read,cx)).unwrap(){break}}
 assert!(read.is_some()&&issued.borrow().is_none());
 super::owned_cells_law::from_original_proof(caller,proof,owner,generation,revision,read.as_ref().unwrap(),maximum);
 let mut close=None;
 for _ in 0..maximum{if caller.host_turn(|cx|cx.with_original_retirement(|cx|read.as_mut().unwrap().begin_close(&mut close,cx))).unwrap(){break}}
 assert!(close.is_some());
 drop(read);
 for _ in 0..maximum{
  if close.as_ref().unwrap().is_empty(){break}
  caller.host_turn(|cx|cx.with_original_retirement(|cx|close.as_mut().unwrap().close_step(cx).map(|_|()))).unwrap();
 }
 assert!(close.as_ref().unwrap().is_empty());
 drop(close);
}

