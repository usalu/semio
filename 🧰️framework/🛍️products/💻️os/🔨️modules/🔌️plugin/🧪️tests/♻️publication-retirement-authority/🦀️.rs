//! ♻️ Every typed-operation publication lane retires a REJECTED authority without faulting per turn.
//!
//! Regression cover for ticket 26/09/09/PROCEDURAL-3D-END-TO-END
//! (`📓️invoke-extension-rejected-authority-2026-09-11.md`): all seven lanes used to answer every
//! incomplete `close_step` of a faulted `Closing` publication with
//! `<lane> publication is retiring a rejected authority`, so the host saw
//! `typed-operation failed: …` on every turn of the drain and `invokeExtension` never completed.
#[derive(Clone,Copy)]
enum IncarnationFixtureStep { Publish, Child, NewReplacement, OwnedDrain, Retire }
fn incarnation_fixture_decision(mounted:&semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation<RetirementApp>,live:u64,step:IncarnationFixtureStep)->(bool,Option<u64>){
 let captured=mounted.document_incarnation.map(|value|value.value());
 if matches!(step,IncarnationFixtureStep::OwnedDrain|IncarnationFixtureStep::Retire){return (true,None)}
 let receipt=match (mounted.genesis_committed_incarnation,mounted.archive_committed_incarnation){(Some(value),None)|(None,Some(value)) if mounted.published_artifact=>Some(value),_=>None};
 let adopt=receipt.filter(|value|captured.and_then(|value|value.checked_add(1))==Some(*value)&&*value==live);
 (captured==Some(live)||adopt.is_some(),adopt)
}

thread_local!{static BANK:std::cell::RefCell<semio_framework_value_testing_admission::EffectBank>=std::cell::RefCell::new(semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::Wallet::from_profile(&serde_json::json!({"items":1<<20,"copyBytes":1<<30,"capacityBytes":1<<30,"releaseBytes":1<<30,"depth":1<<20,"fuel":1<<30}))));}
fn funded<T>(g:semio_framework_value::RetainedCloneGrant,op:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->T)->(T,u128){use semio_framework_value::{RetainedWorkOutcome,RetainedWorkPoll};BANK.with(|bank|{let(poll,_)=bank.borrow_mut().run(g,1<<10,|effect|{let value=op(effect);let work=effect.performed_work();RetainedWorkPoll::<T,std::convert::Infallible>::Complete(RetainedWorkOutcome{result:Ok(value),work})});match poll{RetainedWorkPoll::Complete(turn)=>(turn.result.unwrap_or_else(|never|match never{}),turn.work),RetainedWorkPoll::Pending{..}=>panic!("funded turn stayed pending")}})}
fn driven(g:semio_framework_value::RetainedCloneGrant,op:impl FnMut(&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll)->semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>{semio_framework_value_clone_source_testing::drive::drive(g,1<<10,op)}
fn receiving_turn<R>(cx:&mut semio_framework_job::StepContext<'_>,source_grant:semio_framework_value::RetainedCloneGrant,mut run:impl FnMut(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,usize)->R)->(R,semio_framework_value::RetainedCloneGrant){
 let preparation=semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy().preparation;
 for _ in 0..4_096{
  semio_plugin_testing_laws::artifact_app_laws::fixture_renew_turn(cx,semio_plugin_testing_caller::OriginalFixtureCaller::turn_fuel(),source_grant).unwrap();
  let retained=cx.retained_grant();let body=retained.restricted_by(preparation);let mut scope=None;let mut out=None;
  if cx.with_native_receiving(&mut scope,|receiving,_|{out=Some(run(receiving,body.maximum_copy_bytes));Ok(())}).expect("the fixture opens a native Store receiving turn"){return(out.expect("native Store step ran"),retained)}
 }
 panic!("the fixture never opened a native Store receiving turn")
}
fn paid(cx:&mut semio_framework_job::StepContext<'_>,retained:semio_framework_value::RetainedCloneGrant,advance:&store::os_store::one_item_publication::ArtifactStoreOneItemAdvance){
 use store::os_store::one_item_publication::ArtifactStoreOneItemAdvance;
 let ownership=match advance{ArtifactStoreOneItemAdvance::PreparationProgress(_,ownership)|ArtifactStoreOneItemAdvance::Published(_,ownership)=>*ownership,_=>Default::default()};
 cx.consume_receiving_retained(retained,ownership).expect("the fixture pays the Store receipt");
}
#[cfg(test)]
use semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation;

use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_emission::ArtifactMutationOutcome;
use semio_plugin_decl_views::{ArtifactView, ConfigView, DraftView, InteractionView};
use semio_plugin_composition_publication::PendingArtifactStorePublication;
use semio_plugin_retained_command_operation::typed_operation::PendingPublicationOutcome;
use semio_plugin_interaction::UiAssemblyResult;
use semio_plugin_window_config::{WindowConfigMutation, WindowConfigOwner, WindowConfigOwnerRegistry};
use semio_plugin_window_transient::window_transient::{WindowTransientMutation, WindowTransientOwner, WindowTransientOwnerBundle, WindowTransientOwnerRegistry};
use semio_plugin_testing_laws::artifact_app_laws;
use semio_plugin_testing_laws::artifact_app_laws::close_registered_fixture_app;
use semio_plugin_store_lifecycle::store_lifecycle::{bounded_config_store_disposer, bounded_config_store_one_item_preparation_factory, bounded_document_store_disposer};
use semio_plugin_window_transient::built_text_to_component_tree;
use semio_plugin_testing_fixtures_publication::publication_fixture::presence::mutations::change_publication_presence::ChangePublicationPresence;
use semio_plugin_testing_fixtures_publication::publication_fixture::transient::mutations::change_publication_transient::ChangePublicationTransient;
use semio_plugin_testing_fixtures_publication::publication_fixture::presence::PublicationPresence;
use semio_plugin_testing_fixtures_publication::publication_fixture::presence::mutations::PublicationPresenceMutation;
use semio_plugin_testing_fixtures_publication::publication_fixture::transient::PublicationTransient;
use semio_plugin_testing_fixtures_publication::publication_fixture::transient::mutations::PublicationTransientMutation;
use semio_os_kernel as store;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::config::mutations::change_test_config_selection::ChangeTestConfigSelection;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_count::SetCount;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::config::TestConfig;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::config::mutations::TestConfigMutation;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::TestMutation;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::TestSnapshot;
use semio_framework::{Fault, ViewModel, ViewWindowInstance};
use semio_framework_2d_compute::EngineHandles;
use std::sync::Arc;

#[test]
fn publication_original_work_charges_disjoint_core_and_native_work_once_and_resets_denials(){
 let vectors:serde_json::Value=serde_json::from_str(include_str!("work.json")).unwrap();
 let mut caller=semio_plugin_testing_caller::OriginalWorkFixture::new();
 let mut reported=999;
 for row in vectors["cases"].as_array().unwrap(){
  let native=row["native"].as_u64().unwrap();let core=row["core"].as_u64().unwrap();let fuel=row["fuel"].as_u64().unwrap();
  caller.work_turn(semio_plugin_testing_caller::OriginalWorkFixture::stock(),fuel,|cx|{
   reported=0;let mut observed=0;
   let mut scope=None;let mut prepared=false;
   let opened=cx.with_native_receiving(&mut scope,|control,_|{
    if !control.prepare_work(native+core)?{return Ok(())}
    control.commit_work(u128::from(native))?;observed=native;prepared=true;Ok(())
   })?;
   let admitted=opened&&prepared;
   if admitted{let mut completed=0;for _ in 0..core{completed+=1;}reported=observed+completed;}
   let debit=store::os_store::one_item::original_one_item_turn_work(reported,observed,false)?;
   cx.consume_fuel(debit);
   assert_eq!(reported,row["reported"].as_u64().unwrap());assert_eq!(cx.fuel_remaining(),row["remaining"].as_u64().unwrap());Ok(())
  }).unwrap();
 }
 caller.finish();
}


#[test]
fn mounted_original_close_fault_retains_refused_payload_and_retires_actual_frames(){
 use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneStep};
 use semio_framework_diagnostic::{FaultOrigin,FaultScope,FaultCause,FaultCode};
 use semio_framework_trace::observe_heap_allocations_on_this_thread;
 let corpus:serde_json::Value=serde_json::from_str(include_str!("../../🧵️retained-command/🪟️mounted/♻️frontier/⚠️fault/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 for row in corpus["cases"].as_array().unwrap(){
  let origin=if row["origin"]=="app"{FaultOrigin::App}else{FaultOrigin::Framework};
  let(original,birth)=observe_heap_allocations_on_this_thread(||{
   let mut fault=Fault::new(origin,row["code"].as_str().unwrap().to_owned(),row["message"].as_str().unwrap()).with_param("route","drawingClipboard");
   *fault.scope=FaultScope{plugin_id:Some("draw".into()),app_id:Some("drawing".into()),instance_id:Some("7".into()),module:Some("clipboard".into()),body_key:Some("canvas".into())};
   fault.causes=vec![FaultCause{retained_progress:None,message:"original nested failure".into(),code:Some(FaultCode::new("drawing.original-child"))}];fault
  });
  let pointer=original.message.as_ptr();let original_live=birth.requested_bytes-birth.released_bytes;
  let operation=semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(),semio_framework_job::RevisionId(0),semio_framework_job::Generation(0),17);
  let mut source_scope=artifact_app_laws::OriginalFixtureScope::admit();
  let mut mounted=semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation::<RetirementApp>{
   mounted_origin:None,source_identity:semio_framework_job::OriginalSourceBinding::borrow(source_scope.cx()),original_emission_caller:None,original_emission_decoder:None,original_emission_body:None,
   verb:String::new(),meta:semio_plugin_decl_emission::ActionMeta{ expected_document_revision:None,actor:Default::default(),instance_id:7,view_state:None},operation,document_incarnation: None, genesis_committed_incarnation: None, archive_committed_incarnation: None, canonical_revision:[0;32],artifact_generation:0,config_generation:0,draft_generation:0,presence_generation:0,transient_generation:0,
   window_config_authority:None,window_transient_authority:None,publication_lanes:&[],contract:Some(semio_framework::ToolExecutionContract::bounded_first_step(1 << 20, 1 << 20, 1 << 20, 1 << 20, 7_999)),session:None,session_rejected:None,producer_source:None,producer_request:None,producer_request_retirement:None,reserved_producer:None,reserved_construction:Default::default(),completion:None,completion_retirement:None,publication_retirement:None,output_retirement:None,raw_input:None,output_chunks:None,cancellation_lease:None,cancellation_retirement:None,worker_semantic_pending:false,worker_outcome_pending:false, original_read_wake: None, original_read_wake_retirement: None, retain_composed_result: false,worker_fault_capture:None,identity:None,identity_progress:semio_framework_value::native_encoding::NativeEncodeProgress{completed:0,total:0,owned_bytes:0},worker_resume_pending:false,terminal_seen:true,publication:None,tool_stage:semio_plugin_retained_command_operation::typed_operation::OriginalToolSettlementStage::Capture,tool_press_result:None,pending_artifact_publication:None,publication_failure:Default::default(),pending_stream_abort:None,stream_abort_resident:Default::default(),stream_abort_completed:false,pending_publication_outcome:PendingPublicationOutcome::new(),pending_window_config_receipt:None,pending_child_publication:None,owned_child_group:None,owned_child_committed:false,owned_child_result_pending:false, admission_generation: operation.generation.0, picker_custody: false, outbound_binding: None, committed_witness: None,parent_run_authority:None,captured_child_content:None,captured_child_content_generation:0,page_publication:semio_plugin_retained_command_operation::typed_operation::MountedPagePublication::new(),result_page:None, diagnostics:None,result_page_presented:false,result_sequence:0,publication_progress:0,publication_checkpoint:None,publication_ownership_progress:None,original_retirement_receipt:None,publication_recovery_scope:None,actor_capture:None,actor_capture_pending:semio_plugin_mounted_owner::actor_capture::ActorCapture::new(),publication_stall_streak:0,ui_pending:false,progress:None,progress_pending:false,user_cancel_requested:false,published_artifact:false,published_config:false,published_window_config:false,command_logged:true,interaction_revalidated:false, ordinary_serial: false,
   terminal_fault:row["existingCode"].as_str().map(|code|semio_plugin_decl_app::borrowed_report(FaultOrigin::Framework,code,semio_framework_diagnostic::Severity::Error,"earlier original terminal report",false)),retained_close_fault:Some(original),retained_close_fault_retirement:None,retained_close_fault_refusal:None,stage:semio_plugin_composition_publication::MountedTypedCommandFullOperationStage::Retiring
  };
  {let vectors:serde_json::Value=serde_json::from_str(include_str!("../../🧵️instance/🪆️children/📥️staging/🧱️components/incarnation-freshness.json")).unwrap();let revision=mounted.canonical_revision;let generation=mounted.artifact_generation;for vector in vectors.as_array().unwrap(){let captured=vector["captured"].as_str().unwrap().parse::<u64>().unwrap();let live=vector["live"].as_str().unwrap().parse::<u64>().unwrap();mounted.document_incarnation=Some(semio_plugin_decl_views::CapturedDocumentIncarnation::capture(captured));mounted.artifact_generation=generation.saturating_add(1);assert_eq!(mounted.canonical_revision,revision);assert_eq!(mounted.document_incarnation.unwrap().value(),captured);assert_eq!(mounted.document_incarnation.unwrap().value()==live,vector["publication"].as_bool().unwrap(),"{}",vector["name"]);}mounted.document_incarnation=Some(semio_plugin_decl_views::CapturedDocumentIncarnation::capture(6));
  for step in [IncarnationFixtureStep::Publish,IncarnationFixtureStep::Child,IncarnationFixtureStep::NewReplacement]{assert!(incarnation_fixture_decision(&mounted,6,step).0);assert!(!incarnation_fixture_decision(&mounted,7,step).0);}
  assert!(incarnation_fixture_decision(&mounted,9,IncarnationFixtureStep::OwnedDrain).0);assert!(incarnation_fixture_decision(&mounted,9,IncarnationFixtureStep::Retire).0);
  mounted.genesis_committed_incarnation=Some(7);assert_eq!(incarnation_fixture_decision(&mounted,7,IncarnationFixtureStep::Publish),(false,None));mounted.published_artifact=true;assert_eq!(incarnation_fixture_decision(&mounted,7,IncarnationFixtureStep::Publish),(true,Some(7)));assert_eq!(incarnation_fixture_decision(&mounted,8,IncarnationFixtureStep::Publish),(false,None));
  mounted.genesis_committed_incarnation=None;mounted.archive_committed_incarnation=Some(7);assert_eq!(incarnation_fixture_decision(&mounted,7,IncarnationFixtureStep::Child),(true,Some(7)));mounted.genesis_committed_incarnation=Some(7);assert_eq!(incarnation_fixture_decision(&mounted,7,IncarnationFixtureStep::Child),(false,None));
  mounted.genesis_committed_incarnation=None;mounted.archive_committed_incarnation=None;mounted.published_artifact=false;mounted.document_incarnation=None;mounted.artifact_generation=generation;}

  let mut capacity=0;let mut released=0;let mut frame_released=false;
  for _ in 0..32768{
   if !mounted.close_fault_pending(){break;}
   let demand=mounted.close_fault_demands(32).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes.max(32),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
   for axis in 0..5{
    let mut denied=grant;match axis{0=>denied.maximum_items=0,1 if demand.copy_bytes>0=>denied.maximum_copy_bytes=demand.copy_bytes-1,2 if demand.capacity_bytes>0=>denied.maximum_capacity_bytes-=1,3 if demand.release_bytes>0=>denied.maximum_release_bytes-=1,4 if demand.depth>0=>denied.maximum_depth-=1,_=>continue};
    let(step,heap)=observe_heap_allocations_on_this_thread(||funded(denied,|effect|mounted.close_fault_step(effect)).0.unwrap());assert_eq!(heap,Default::default());assert_eq!(step.progress(),Default::default());assert!(mounted.close_fault_pending());assert!(!mounted.terminal_is_empty());if let Some(fault)=mounted.retained_close_fault.as_ref(){assert_eq!(fault.message.as_ptr(),pointer);}
   }
   let terminal_frame=mounted.retained_close_fault_retirement.as_ref().is_some_and(|owner|owner.terminal_is_empty());
   let(step,heap)=observe_heap_allocations_on_this_thread(||funded(grant,|effect|mounted.close_fault_step(effect)).0.unwrap());assert!(step.progress().fits(grant));assert_eq!(heap.requested_bytes,step.progress().retained_capacity_bytes);assert_eq!(heap.released_bytes,step.progress().released_bytes);capacity+=heap.requested_bytes;released+=heap.released_bytes;
   if terminal_frame{assert!(matches!(step,RetainedCloneStep::Progress(_)));assert_eq!(heap.released_bytes,demand.release_bytes);frame_released=true;}
  }
  assert!(frame_released&&mounted.terminal_is_empty());assert_eq!(released,original_live+capacity);let report=mounted.terminal_fault.as_ref().unwrap();let mut frame=[0;480];let len=report.framed_page_bytes(&mut frame);let independent:serde_json::Value=serde_json::from_slice(&frame[..len]).unwrap();assert_eq!(independent["code"],row["existingCode"].as_str().unwrap_or(row["code"].as_str().unwrap()));if row["existingCode"].is_null(){assert_eq!(independent["message"],row["message"]);}drop(mounted);source_scope.retire();
 }
}

const RETIREMENT_AUTHORITY_FIXTURE_JSON: &str = include_str!("../🧫️fixtures/♻️publication-retirement-authority/🔣️.json");

/// 🪟️ The one window kind both window lanes of this fixture partition under.
const RETIREMENT_WINDOW_KIND: &str = "publication-retirement-window";

#[doc(hidden)]
pub fn fixture() -> serde_json::Value {
    let fixture: serde_json::Value = serde_json::from_str(RETIREMENT_AUTHORITY_FIXTURE_JSON).expect("publication retirement authority fixture parses");
    assert_eq!(fixture["schema"], "framework.plugin.publication-retirement-authority.v1");
    fixture
}

#[doc(hidden)]
pub fn grant(fixture: &serde_json::Value) -> store::os_store::one_item::ArtifactStoreOneItemGrant {
    let bytes=fixture["grant"]["maximumBytes"].as_u64().expect("fixture grant bytes")as usize;
    store::os_store::one_item::ArtifactStoreOneItemGrant{maximum_items:fixture["grant"]["maximumItems"].as_u64().expect("fixture grant items")as usize,maximum_copy_bytes:bytes,maximum_capacity_bytes:bytes,maximum_release_bytes:bytes,maximum_depth:128}
}

//#region ♻️RetirementFixtureLeaves
fn presence_footprint(_: &PublicationPresenceMutation) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
    Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_ephemeral_item(size_of::<PublicationPresenceMutation>()))
}

fn presence_transfer(mutation: PublicationPresenceMutation) -> PublicationPresence {
    let PublicationPresenceMutation::ChangePublicationPresence(value) = mutation;
    PublicationPresence { revision: value.revision }
}

fn presence_preparation_factory() -> Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<PublicationPresence, PublicationPresenceMutation>> {
    Arc::new(store::ArtifactEphemeralTransferPreparationFactory::new(
        presence_footprint,
        presence_transfer,
        Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<PublicationPresence>::default()),
        Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<PublicationPresenceMutation>::default()),
    ))
}

fn transient_footprint(_: &PublicationTransientMutation) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
    Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_ephemeral_item(size_of::<PublicationTransientMutation>()))
}

fn transient_transfer(mutation: PublicationTransientMutation) -> PublicationTransient {
    let PublicationTransientMutation::ChangePublicationTransient(value) = mutation;
    PublicationTransient { revision: value.revision }
}

fn transient_preparation_factory() -> Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<PublicationTransient, PublicationTransientMutation>> {
    Arc::new(store::ArtifactEphemeralTransferPreparationFactory::new(
        transient_footprint,
        transient_transfer,
        Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<PublicationTransient>::default()),
        Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<PublicationTransientMutation>::default()),
    ))
}

struct RetirementWindowConfigOwner;

impl WindowConfigOwner for RetirementWindowConfigOwner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = RETIREMENT_WINDOW_KIND;
    const SCHEMA: &'static str = "plugin.testkit.publication-retirement-window-config";
    const MAXIMUM_PUBLICATION_BYTES: usize = 1_024;
    type State = TestConfig;
    type Mutation = TestConfigMutation;
    type Edit=semio_plugin_testing_fixtures::test_app_mutation_fixture::config::preparation::SelectionRetainedEdit;
    const MAXIMUM_PREPARATION_DEPTH:usize=64;
    fn build_retained_edit()->std::sync::Arc<Self::Edit>{std::sync::Arc::new(semio_plugin_testing_fixtures::test_app_mutation_fixture::config::preparation::SelectionRetainedEdit)}

    fn preparation_source_birth()->semio_framework_value::retained_clone::RetainedCloneBirthDemand{semio_plugin_window_config::bounded_window_config_preparation_source_birth::<Self>()}
    fn build_store_owners(grant:semio_framework_value::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>,semio_framework_value::RetainedCloneProgress),store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State,Self::Mutation>> {
        semio_plugin_window_config::bounded_window_config_store_owners::<Self>(grant)
    }

    fn build_one_item_preparation_factory() -> Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> {
        semio_plugin_window_config::bounded_window_config_preparation_factory::<Self>()
    }

    fn build_store_disposer() -> Box<dyn semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> {
        semio_plugin_window_config::bounded_window_config_store_disposer::<Self>()
    }
}

struct RetirementWindowTransientOwner;

impl WindowTransientOwner for RetirementWindowTransientOwner {
    fn owners_birth_demands()->semio_framework_value::RetirementDemand{semio_plugin_window_transient::window_transient::transfer_owners_birth_demands::<Self::State,Self::Mutation>()}
    const WINDOW_KIND_ID: &'static str = RETIREMENT_WINDOW_KIND;
    type State = PublicationTransient;
    type Mutation = PublicationTransientMutation;

    fn committed_text_selection(state:&Self::State)->Option<Option<semio_plugin_window_transient::window_transient::CommittedWindowTextSelection>>{Some(Some(semio_plugin_window_transient::window_transient::CommittedWindowTextSelection{start:state.revision,end:state.revision,splice:0}))}

    fn build_owners() -> WindowTransientOwnerBundle<Self::State, Self::Mutation> {
        semio_plugin_testing_fixtures_publication::window_transient_owners::owners()
    }
}
//#endregion ♻️RetirementFixtureLeaves

//#region ♻️RetirementFixtureApp
/// 🧪️ The one fixture app that owns a REAL store on every publication lane at once, so the shared
/// retirement law can be driven against seven concrete publication types rather than a stand-in.
#[derive(Default)]
struct RetirementApp;

impl ArtifactApp for RetirementApp {
    const DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.test.publication-retirement", standard: semio_framework_artifact_reference::StandardId("1"), subset: semio_framework_artifact_reference::SubsetId::ANY };
    const APP_ID: &'static str = "testkit-publication-retirement";
    const DOCUMENT_SCHEMA: &'static str = "semio.testkit-publication-retirement/v1";
    type Snapshot = TestSnapshot;
    type Mutation = TestMutation;
    type Config = TestConfig;
    type ConfigMutation = TestConfigMutation;
    type Draft = TestConfig;
    type DraftMutation = TestConfigMutation;
    type Presence = PublicationPresence;
    type PresenceMutation = PublicationPresenceMutation;
    type Transient = PublicationTransient;
    type TransientMutation = PublicationTransientMutation;
    type Command = PublicationTransientMutation;

    fn retained_typed_window_config_target<'a>(_verb: &str, _command: &'a Self::Command, view: Option<&'a ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        Ok(view.and_then(|view| view.focused_window_id.as_deref()).map(|id| (id, RETIREMENT_WINDOW_KIND)))
    }

    fn register_window_config_owners(registry: &mut WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<RetirementWindowConfigOwner>()
    }

    fn register_window_transient_owners(registry: &mut WindowTransientOwnerRegistry) -> Result<(), Fault> {
        registry.register::<RetirementWindowTransientOwner>()
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(bounded_config_store_disposer::<Self::Draft, Self::DraftMutation>())
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(bounded_config_store_one_item_preparation_factory::<Self::Snapshot, Self::Mutation>("retirement-doc", 1_024))
    }

    fn build_config_store_one_item_preparation_factory() -> Option<Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(bounded_config_store_one_item_preparation_factory::<Self::Config, Self::ConfigMutation>("retirement-cfg", 1_024))
    }

    fn build_draft_store_one_item_preparation_factory() -> Option<Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Draft, Self::DraftMutation>>> {
        Some(bounded_config_store_one_item_preparation_factory::<Self::Draft, Self::DraftMutation>("retirement-draft", 1_024))
    }

    fn build_presence_store_one_item_preparation_factory() -> Option<Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Presence, Self::PresenceMutation>>> {
        Some(presence_preparation_factory())
    }

    fn build_transient_store_one_item_preparation_factory() -> Option<Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> {
        Some(transient_preparation_factory())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_plugin_decl_views::presence_retirement::bounded_presence_store_disposer::<Self::Presence,Self::PresenceMutation>())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin_transient_publication::transient_publication::bounded_transient_store_disposer::<Self::Transient,Self::TransientMutation>())
    }

    fn build_presence_local_root_retirement_factory() -> Option<Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(Arc::new(semio_framework_value::factory::SharedValueRetirementFactory::<PublicationPresence>::default()))
    }

    fn build_presence_peer_retirement_factory() -> Option<Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(Arc::new(semio_framework_value::factory::SharedValueRetirementFactory::<PublicationPresence>::default()))
    }

    fn build_transient_local_root_retirement_factory() -> Option<Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(Arc::new(semio_framework_value::factory::SharedValueRetirementFactory::<PublicationTransient>::default()))
    }

    fn reference_birth()->Option<fn()->Result<TestSnapshot,semio_framework::Fault>>{Some(||{
        Ok(TestSnapshot::default())
    })}

    async fn handle(
        _command: &PublicationTransientMutation,
        _doc: &ArtifactView<'_, TestSnapshot>,
        _cfg: &ConfigView<'_, TestConfig>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&ViewModel>,
        _draft: &DraftView<'_, TestConfig>,
        _engines: &EngineHandles,
    ) -> ArtifactMutationOutcome<TestMutation, TestConfigMutation, TestConfigMutation> {
        Ok(Default::default())
    }

    async fn render(_body_key: &str, doc: &ArtifactView<'_, TestSnapshot>, _cfg: &ConfigView<'_, TestConfig>, _view_state: &ViewModel) -> UiAssemblyResult<semio_ui_runtime::ComponentTree> {
        built_text_to_component_tree(semio_ui_locale::Label::data(format!("count={}", doc.snapshot.count)))
    }
}
//#endregion ♻️RetirementFixtureApp

//#region ♻️RetirementDrivers

/// 🎟️ Obtains the real app issuer lease under the original fixture caller.
fn retirement_lease(app:&mut semio_plugin_instance_app::VcsArtifactApp<RetirementApp>,key:semio_plugin_operation::ToolOperationKey,cx:&mut semio_framework_job::StepContext<'_>)->semio_plugin_operation::ToolCancellationLease{
 artifact_app_laws::ensure_fixture_cancellation_issuer(app,cx).expect("original issuer birth");
 for _ in 0..100_000{if let Some(lease)=app.tools.tool_cancellations.begin(&key,cx).expect("original lease admission"){return lease}}
 panic!("original retirement lease admission stalled")
}

/// 🧾️ Reconciles the actual publisher receipt against the same original caller.
fn publish_retirement_unit(app:&mut semio_plugin_instance_app::VcsArtifactApp<RetirementApp>,mounted:&mut MountedTypedCommandFullOperation<RetirementApp>,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure>{
 let grant=artifact_app_laws::fixture_mounted_policy().maintenance;
 let before=cx.retained_progress();let fuel=cx.fuel_remaining();
 let result=cx.with_retained_loan(grant,|same|app.typed_ctx().publish_mounted_typed_operation_unit(mounted,grant,same).map_err(semio_framework_job::OriginalTurnFailure::from));
 if let Some((_,progress))=mounted.publication_ownership_progress.take(){
  let unposted=semio_plugin_ownership::bounded_ownership::original_lifecycle_unposted(progress,before,cx.retained_progress())?;
  cx.consume_retained(unposted)?;
  if progress.copied_items>0&&cx.fuel_remaining()==fuel{cx.consume_fuel(1)}
 }
 result.map_err(Into::into)
}


/// ♻️ Pays only the unposted portion of the genuine maintenance frontier.
fn retirement_frontier(mounted:&mut MountedTypedCommandFullOperation<RetirementApp>,cx:&mut semio_framework_job::StepContext<'_>,grant:semio_framework_value::RetainedCloneGrant)->Result<semio_framework_value::retained_clone::RetainedCloneStep,semio_framework_job::OriginalTurnFailure>{
 let before=cx.retained_progress();let fuel=cx.fuel_remaining();
 let step=cx.with_retained_loan(grant,|same|mounted.granted_retirement_step(same,grant))?;
 let progress=step.progress();
 let unposted=semio_plugin_ownership::bounded_ownership::original_lifecycle_unposted(progress,before,cx.retained_progress())?;
 cx.consume_retained(unposted)?;
 if progress.copied_items>0&&cx.fuel_remaining()==fuel{cx.consume_fuel(1)}
 Ok(step)
}

/// 🔭️ Drives ONE rejected publication through the shared retirement law and reports how many
/// incomplete turns it answered with `Ok` before its terminal turn.
fn mounted_rejection(app:&mut semio_plugin_instance_app::VcsArtifactApp<RetirementApp>,pending:PendingArtifactStorePublication<RetirementApp>,cx:&mut semio_framework_job::StepContext<'_>)->semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation<RetirementApp>{
 let revision=app.stores.store.content_revision_now();
 let operation=semio_framework_job::Operation::new(semio_framework_job::OperationId(1),semio_framework_job::RevisionId(u64::from_be_bytes(revision[..8].try_into().unwrap())),semio_framework_job::Generation(app.stores.store.generation_now()),17);
 let lease=retirement_lease(app,semio_plugin_operation::ToolOperationKey{app_instance_id:7,document:semio_plugin_operation::ArtifactDocumentAuthority(7),operation_id:operation.operation,base_revision:operation.base_revision,generation:operation.generation},cx);
 semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation{
  mounted_origin:None,source_identity:semio_framework_job::OriginalSourceBinding::borrow(cx),original_emission_caller:None,original_emission_decoder:None,original_emission_body:None,
  verb:String::new(),meta:semio_plugin_decl_emission::ActionMeta{ expected_document_revision:None,actor:Default::default(),instance_id:7,view_state:None},operation,document_incarnation: None, genesis_committed_incarnation: None, archive_committed_incarnation: None, canonical_revision:revision,artifact_generation:app.stores.store.generation_now(),config_generation:app.stores.config_store.generation_now(),draft_generation:app.stores.draft_store.generation_now(),presence_generation:app.stores.presence_store.generation_now(),transient_generation:app.stores.transient_store.generation_now(),
  window_config_authority:None,window_transient_authority:None,publication_lanes:&[],contract:Some(semio_framework::ToolExecutionContract::bounded_first_step(1 << 20, 1 << 20, 1 << 20, 1 << 20, 7_999)),session:None,session_rejected:None,producer_source:None,producer_request:None,producer_request_retirement:None,reserved_producer:None,reserved_construction:Default::default(),completion:None,completion_retirement:None,publication_retirement:None,output_retirement:None,raw_input:None,output_chunks:None,cancellation_lease:Some(lease),worker_semantic_pending:false,worker_outcome_pending:false, original_read_wake: None, original_read_wake_retirement: None, retain_composed_result: false,worker_fault_capture:None,identity:None,identity_progress:semio_framework_value::native_encoding::NativeEncodeProgress{completed:0,total:0,owned_bytes:0},worker_resume_pending:false,terminal_seen:true,publication:Some(semio_plugin_decl_app::tool_contract::ArtifactToolCompletionValue::Emit(Ok(Default::default()),Default::default())),tool_stage:semio_plugin_retained_command_operation::typed_operation::OriginalToolSettlementStage::Complete,tool_press_result:None,pending_stream_abort:None,stream_abort_resident:Default::default(),stream_abort_completed:false,publication_failure:Default::default(),pending_artifact_publication:Some(pending),pending_publication_outcome:PendingPublicationOutcome::new(),pending_window_config_receipt:None,cancellation_retirement:None,pending_child_publication:None,owned_child_group:None,owned_child_committed:false,owned_child_result_pending:false, admission_generation: operation.generation.0, picker_custody: false, outbound_binding: None, committed_witness: None,parent_run_authority:None,captured_child_content:None,captured_child_content_generation:0,page_publication:semio_plugin_retained_command_operation::typed_operation::MountedPagePublication::new(),result_page:None, diagnostics:None,result_page_presented:false,result_sequence:0,publication_progress:0,publication_checkpoint:None,publication_ownership_progress:None,original_retirement_receipt:None,publication_recovery_scope:None,actor_capture:None,actor_capture_pending:semio_plugin_mounted_owner::actor_capture::ActorCapture::new(),publication_stall_streak:0,ui_pending:false,progress:None,progress_pending:false,user_cancel_requested:false,published_artifact:false,published_config:false,published_window_config:false,command_logged:true,interaction_revalidated:false, ordinary_serial: false,retained_close_fault: None,retained_close_fault_retirement:None,retained_close_fault_refusal:None, terminal_fault:None,stage:semio_plugin_composition_publication::MountedTypedCommandFullOperationStage::Publishing
 }
}
#[doc(hidden)]
pub fn granted(demand:semio_framework_value::RetirementDemand)->semio_framework_value::retained_clone::RetainedCloneGrant{
 semio_framework_value::retained_clone::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth}
}
async fn drive_rejected_retirement(app:&mut semio_plugin_instance_app::VcsArtifactApp<RetirementApp>,pending:PendingArtifactStorePublication<RetirementApp>,row:&serde_json::Value,cx:&mut semio_framework_job::StepContext<'_>)->usize{
 let lane=pending.lane().0;
 let reason=row["supersededFault"].as_str().unwrap();
 assert!(pending.is_closing());
 assert_eq!(pending.fault(),Some(reason));
 let generations=(app.stores.store.generation_now(),app.stores.config_store.generation_now(),app.stores.draft_store.generation_now(),app.stores.presence_store.generation_now(),app.stores.transient_store.generation_now());
 let mut mounted=mounted_rejection(app,pending,cx);
 let mut turns=0;
 for _ in 0..8192{
  publish_retirement_unit(app, &mut mounted,cx).expect("publication pauses until retained outcome delivery");
  if !mounted.pending_publication_outcome.pending()&&mounted.pending_artifact_publication.is_none(){break;}
  assert!(mounted.result_page.is_none(),"no premature terminal while original publication body or frame remains");
  let demand=mounted.granted_retirement_demands(512).expect("actual frontier quote");
  let grant=granted(demand);
  let before=(mounted.pending_publication_outcome.phase,mounted.pending_artifact_publication.is_some(),mounted.terminal_fault.is_some());
  let step=retirement_frontier(&mut mounted,cx,semio_framework_value::retained_clone::RetainedCloneGrant{maximum_items:0,..grant}).unwrap();
  assert_eq!(step.progress(),Default::default());
  assert!(before==(mounted.pending_publication_outcome.phase,mounted.pending_artifact_publication.is_some(),mounted.terminal_fault.is_some()),"denied grant preserves publication custody and report");
  if demand.copy_bytes!=0{
   let step=retirement_frontier(&mut mounted,cx,semio_framework_value::retained_clone::RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant}).unwrap();
   assert_eq!(step.progress(),Default::default());
   assert!(before==(mounted.pending_publication_outcome.phase,mounted.pending_artifact_publication.is_some(),mounted.terminal_fault.is_some()),"denied grant preserves publication custody and report");
  }
  let step=retirement_frontier(&mut mounted,cx,grant).expect("actual four-currency maintenance frontier");
  assert!(step.progress().copied_bytes<=grant.maximum_copy_bytes&&step.progress().retained_capacity_bytes<=grant.maximum_capacity_bytes&&step.progress().released_bytes<=grant.maximum_release_bytes);
  turns+=1;
 }
 assert!(mounted.pending_artifact_publication.is_none()&&!mounted.pending_publication_outcome.pending(),"original body and frame close before delivery");
 assert_eq!(generations,(app.stores.store.generation_now(),app.stores.config_store.generation_now(),app.stores.draft_store.generation_now(),app.stores.presence_store.generation_now(),app.stores.transient_store.generation_now()),"rejected private candidate never commits");
 if lane==semio_plugin_decl_app::tool_contract::TypedOperationResultLane::WindowTransient{
  assert!(mounted.terminal_fault.is_none()&&mounted.result_page.is_none(),"window transient retains its deliberate lenient policy");
  mounted.stage=semio_plugin_composition_publication::MountedTypedCommandFullOperationStage::Retiring;
 }else{
  publish_retirement_unit(app, &mut mounted,cx).expect("one final fault after physical retirement");
  let mut page=artifact_app_laws::present_fixture_mounted_page(&mut mounted,artifact_app_laws::fixture_mounted_policy().preparation,cx).expect("financed public projection").expect("single final fault");
  assert_eq!(page.lane,semio_plugin_decl_app::tool_contract::TypedOperationResultLane::Fault);
  let fault=semio_plugin_decl_app::tool_contract::decode_typed_operation_fault_page(page.bytes());
  assert_eq!(fault.code.0,"interactive-job.publication-rejected");
  assert_eq!(fault.message,reason);
  assert!(artifact_app_laws::present_fixture_mounted_page(&mut mounted,artifact_app_laws::fixture_mounted_policy().preparation,cx).unwrap().is_none(),"fault terminal cannot repeat before ACK");
  assert!(mounted.acknowledge_result_page(crate::app_testing::artifact_app_laws::close_fixture_result_page(&mut page,crate::app_testing::artifact_app_laws::fixture_mounted_policy().close,cx).expect("original page closes")).unwrap());
assert!(artifact_app_laws::retire_fixture_acknowledged_mounted_page(&mut mounted,artifact_app_laws::fixture_mounted_policy().close,cx).expect("financed public producer retirement"));
 }
 app.tools.tool_operations.insert_admitted(1,Box::new(mounted));
 turns
}

/// ✅️ Publishes one ephemeral mutation to completion, which is what moves the store past the
/// generation an already-begun sibling publication captured. It is NOT retired here: its displaced
/// root stays co-owned by the rejected sibling's own base read until that sibling has retired, so
/// the superseding owner is retired last.
fn publish_ephemeral<P: Send + Sync + 'static, M>(
    publication: &mut store::ArtifactEphemeralOneItemPublication<P, M>,
    grant: store::os_store::one_item::ArtifactStoreOneItemGrant,
    mut advance: impl FnMut(&mut store::ArtifactEphemeralOneItemPublication<P, M>, store::os_store::one_item::ArtifactStoreOneItemGrant) -> Result<store::os_store::one_item_publication::ArtifactStoreOneItemAdvance, String>,
) {
    for _ in 0..4_096 {
        if matches!(advance(publication, grant).expect("superseding ephemeral publication advances"), store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_, _)) {
            assert!(publication.acknowledge());
            return;
        }
    }
    panic!("superseding ephemeral publication never published");
}

/// 🛌️ Retires a publication the store accepted — the same shared law, whose terminal turn owes the
/// host nothing because nothing rejected it.
fn retire_accepted(pending:&mut PendingArtifactStorePublication<RetirementApp>,_grant:store::os_store::one_item::ArtifactStoreOneItemGrant){
 pending.continue_close();
 for _ in 0..8192{
  if pending.terminal_is_empty(){return;}
  let demand=pending.retirement_demands(512).expect("accepted original quote");
  driven(granted(demand),|effect|pending.close_step(effect)).result.expect("accepted original four-currency retirement");
 }
 panic!("accepted original never reached terminal emptiness");
}

fn retirement_view() -> ViewModel {
    ViewModel {
        window_id: Some("publication-retirement-window-left".into()),
        window_instances: vec![ViewWindowInstance { id: "publication-retirement-window-left".into(), window_kind_id: RETIREMENT_WINDOW_KIND.into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }
}

#[semio_framework_async_macros::async_test]
async fn typed_window_config_input_can_select_a_sibling_without_a_publication_lane() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("window-config-input.json")).unwrap();
    let mut caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();
    let mut cx = caller.context();
    let grant = cx.retained_grant();
    let policy = artifact_app_laws::fixture_mounted_policy();
    let mut app = artifact_app_laws::new_app::<RetirementApp>(protocol::ActorId("fixture".into()), policy, &mut artifact_app_laws::fixture_identity()).await;
    let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id = fixture["source"].as_str().map(str::to_owned);
    view.window_instances = fixture["instances"].as_array().unwrap().iter().map(|instance| ViewWindowInstance {
        id: instance["id"].as_str().unwrap().into(),
        window_kind_id: instance["kind"].as_str().unwrap().into(),
    }).collect();
    for instance in fixture["instances"].as_array().unwrap().iter().filter(|instance| instance["mounted"] == true) {
        let id = instance["id"].as_str().unwrap();
        let kind = instance["kind"].as_str().unwrap();
        let mut initialized = false;
        for _ in 0..8192 {
            artifact_app_laws::fixture_renew_turn(&mut cx, semio_plugin_testing_caller::OriginalFixtureCaller::turn_fuel(), grant).unwrap();
            if app.stores.window_config_store.ensure_for_target(Some(&view), id, kind, &mut cx).unwrap() {
                initialized = true;
                break;
            }
        }
        assert!(initialized, "fixture did not mount {id}");
    }
    let command = ChangePublicationTransient { revision: 1 }.into();
    for row in fixture["cases"].as_array().unwrap() {
        view.focused_window_id = row["target"].as_str().map(str::to_owned);
        let meta = semio_plugin_decl_emission::ActionMeta {
            expected_document_revision: None,
            actor: "fixture".into(),
            instance_id: 7,
            view_state: Some(semio_plugin_testing_laws::receive_view_fixture(view.clone(), semio_plugin_testing_laws::OriginalWorkFixture::stock())),
        };
        let captured = app.dispatch_ctx().capture_window_config_authority(&command, &meta).await;
        if let Some(expected) = row["input"].as_str() {
            let authority = captured.unwrap().unwrap();
            assert_eq!(authority.window_id, expected);
            assert_eq!(Some(authority.window_kind_id.as_str()), fixture["kind"].as_str());
            assert!(authority.snapshot.get::<RetirementWindowConfigOwner>().is_some());
        } else {
            let Err(fault) = captured else { panic!("unexpected capture for {row}"); };
            assert!(fault.to_string().contains(row["fault"].as_str().unwrap()), "{fault}");
        }
    }
    close_registered_fixture_app(&mut app, policy, &mut cx).unwrap();
    let fuel = cx.fuel_remaining();
    drop(cx);
    caller.retire(fuel).unwrap();
}

fn document_mutation(value: i32) -> TestMutation {
    SetCount { value }.into()
}

#[semio_framework_async_macros::async_test]
async fn mounted_publication_drains_closing_store_without_a_maintenance_turn() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("publication-close.json")).unwrap();
    let mut caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();
    let mut cx = caller.context();
    let policy = artifact_app_laws::fixture_mounted_policy();
    let mut app = artifact_app_laws::new_app::<RetirementApp>(protocol::ActorId("fixture".into()), policy, &mut artifact_app_laws::fixture_identity()).await;
    let mut publication = app.stores.store.begin_apply_batch(
        semio_framework_job::OperationId(1),
        app.stores.store.generation_now(),
        app.stores.store.content_revision_now(),
        "fixture".into(),
        vec![document_mutation(fixture["mutationValue"].as_i64().unwrap() as i32)],
        store::os_store::store_schema::HistoryLane::Document,
        app.stores.artifact_one_item_factory.as_ref(),
        None,
    ).unwrap_or_else(|rejection| panic!("Store admission failed: {}", rejection.into_owners().0));
    publication.begin_close();
    let mut mounted = mounted_rejection(&mut app, PendingArtifactStorePublication::Artifact(publication), &mut cx);
    let before = cx.retained_progress();
    let denied = semio_framework_value::retained_clone::RetainedCloneGrant {
        maximum_items: fixture["deniedItems"].as_u64().unwrap() as usize,
        ..policy.maintenance
    };
    cx.with_retained_loan(denied, |same| {
        app.typed_ctx().publish_mounted_typed_operation_unit(&mut mounted, denied, same)?;
        Ok(())
    }).unwrap();
    assert_eq!(cx.retained_progress(), before);
    assert!(mounted.pending_artifact_publication.as_ref().unwrap().is_closing());
    for _ in 0..fixture["turnLimit"].as_u64().unwrap() {
        if mounted.pending_artifact_publication.is_none() {
            break;
        }
        publish_retirement_unit(&mut app, &mut mounted, &mut cx).unwrap();
    }
    assert_eq!(mounted.pending_artifact_publication.is_some(), fixture["pendingAfterClose"].as_bool().unwrap());
    assert_eq!(mounted.terminal_fault.is_some(), fixture["faultAfterClose"].as_bool().unwrap());
    assert!(cx.retained_progress().released_bytes > before.released_bytes);
    mounted.stage = semio_plugin_composition_publication::MountedTypedCommandFullOperationStage::Retiring;
    app.tools.tool_operations.insert_admitted(1, Box::new(mounted));
    close_registered_fixture_app(&mut app, policy, &mut cx).unwrap();
    let fuel = cx.fuel_remaining();
    drop(cx);
    caller.retire(fuel).unwrap();
}

/// 🧷️ A typed Source outcome stays resident until its exact mounted handoff is funded.
#[semio_framework_async_macros::async_test]
async fn mounted_publication_defers_source_outcome_handoff_until_funded() {
    let mut caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();
    let mut cx = caller.context();
    let policy = artifact_app_laws::fixture_mounted_policy();
    let mut app = artifact_app_laws::new_app::<RetirementApp>(protocol::ActorId("fixture".into()), policy, &mut artifact_app_laws::fixture_identity()).await;
    let mut publication = app.stores.store.begin_apply_batch(
        semio_framework_job::OperationId(1), app.stores.store.generation_now(), app.stores.store.content_revision_now(),
        "fixture".into(), vec![document_mutation(1)], store::os_store::store_schema::HistoryLane::Document,
        app.stores.artifact_one_item_factory.as_ref(), None,
    ).unwrap_or_else(|rejection| panic!("Store admission failed: {}", rejection.into_owners().0));
    publication.begin_close();
    let mut mounted = mounted_rejection(&mut app, PendingArtifactStorePublication::Artifact(publication), &mut cx);
    let mut scope = None;
    for _ in 0..100_000 {
        let fuel = cx.fuel_remaining();
        if cx.with_native_retirement_receiving_value(&mut scope, (policy.maintenance, fuel.min(1024)), |_, _, _| {
            Ok::<Result<(), semio_framework_value::OriginalReceivingPrimary>, semio_framework_value::ValueError>(Ok(()))
        }).expect("original Source outcome admission") { break; }
    }
    mounted.publication_recovery_scope = Some(scope.expect("original Source outcome retained"));
    let demand = mounted.granted_retirement_demands(512).expect("Source outcome handoff quote");
    assert!(demand.copy_bytes > 0);
    let funded = granted(demand);
    let before = cx.retained_progress();
    let denied = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..funded };
    assert_eq!(retirement_frontier(&mut mounted, &mut cx, denied).unwrap().progress(), Default::default());
    assert_eq!(cx.retained_progress(), before);
    assert!(mounted.publication_recovery_scope.is_some());
    assert!(mounted.pending_artifact_publication.is_some());
    let source = std::ptr::from_ref(mounted.publication_recovery_scope.as_ref().unwrap());
    cx.with_retained_loan(funded, |same| {
        let saved = *semio_framework_job::testkit::retained_progress_mut(same);
        semio_framework_job::testkit::retained_progress_mut(same).copied_bytes = usize::MAX;
        let refused = mounted.granted_retirement_step(same, funded);
        *semio_framework_job::testkit::retained_progress_mut(same) = saved;
        assert!(refused.is_err(), "cumulative copy overflow must refuse before Source handoff");
        Ok(())
    }).expect("fixture loan remains unchanged after overflow refusal");
    assert_eq!(std::ptr::from_ref(mounted.publication_recovery_scope.as_ref().unwrap()), source, "overflow preserves the same original Source outcome");
    assert!(mounted.pending_artifact_publication.is_some());
    let step = retirement_frontier(&mut mounted, &mut cx, funded).expect("funded original Source outcome handoff");
    assert_eq!(step.progress().copied_bytes, demand.copy_bytes);
    assert!(mounted.publication_recovery_scope.is_none());
    assert!(mounted.pending_artifact_publication.is_some(), "publication closes after the Source handoff");
    for _ in 0..8192 {
        if mounted.pending_artifact_publication.is_none() { break; }
        publish_retirement_unit(&mut app, &mut mounted, &mut cx).unwrap();
    }
    assert!(mounted.pending_artifact_publication.is_none());
    mounted.stage = semio_plugin_composition_publication::MountedTypedCommandFullOperationStage::Retiring;
    app.tools.tool_operations.insert_admitted(1, Box::new(mounted));
    close_registered_fixture_app(&mut app, policy, &mut cx).unwrap();
    let fuel = cx.fuel_remaining();
    drop(cx);
    caller.retire(fuel).unwrap();
}

fn admit_window_config_publication(registry: &mut WindowConfigOwnerRegistry, operation: semio_framework_job::OperationId, authority: &semio_plugin_window_config::WindowConfigAuthority, mutation: WindowConfigMutation, grant: semio_framework_value::RetainedCloneGrant, cx: &mut semio_framework_job::StepContext<'_>) -> Box<dyn semio_plugin_window_config::ErasedWindowConfigPublication> {
    let (turn, work) = cx.with_original_effect(grant, |_, effect| registry.local_actor_id().0.admit_clone(effect)).unwrap().expect("the original actor clone receives its paid effect");
    cx.consume_work(work); let (actor, progress) = turn.result.unwrap(); cx.consume_retained(progress).expect("the fixture pays the original actor capture");
    let mut actor = Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(actor).map_err(|(error, _)| error).unwrap());
    let mut mutations = vec![mutation];
    let (publication, progress) = registry.admit_begin(operation, &mut actor, &mut mutations, authority, grant).unwrap().expect("window config publication admitted");
    cx.consume_retained(progress).expect("the fixture pays the original Window frame");
    publication
}

#[doc(hidden)]
pub fn config_mutation(value: &str) -> TestConfigMutation {
    ChangeTestConfigSelection { selected: Some(value.to_string()) }.into()
}
//#endregion ♻️RetirementDrivers

/// 🪢️ The superseding owner is retired LAST: until the rejected sibling has drained, both
/// still co-own the root the superseding write displaced.
#[semio_framework_async_macros::async_test]
async fn every_publication_lane_retires_a_rejected_authority_without_faulting_each_turn() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original caller policy admission");let mut original_context=original_caller.context();let cx=&mut original_context;let source_grant=cx.retained_grant();let result=async{
    let fixture = fixture();
    let grant = grant(&fixture);
    let rows = fixture["lanes"].as_array().expect("fixture lanes").clone();
    let minimum_turns = fixture["law"]["minimumIncompleteTurnsWhileRejected"].as_u64().expect("fixture minimum turns") as usize;
    assert_eq!(rows.len(), 7, "the law covers every publication lane");
    assert_eq!(fixture["law"]["incompleteRetirementTurnIsOk"], true);
    let operation = semio_framework_job::OperationId(1);
    let mut app = semio_plugin_testing_laws::artifact_app_laws::new_app::<RetirementApp>(protocol::ActorId("fixture".into()), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity()).await;
    let view = retirement_view();
    let window_config_authority = app.stores.window_config_store.capture(Some(&view)).await.expect("window config capture").expect("registered window config owner");
    let window_transient_authority = app.stores.window_transient_store.capture(Some(&view)).expect("window transient capture").expect("registered window transient owner");

    for row in &rows {
        let mut superseding_owner: Option<PendingArtifactStorePublication<RetirementApp>> = None;
        let mut pending = match row["id"].as_str().expect("fixture lane id") {
            "artifact" => {
                let publication = app
                    .stores.store
                    .begin_apply_batch(operation, app.stores.store.generation_now(), app.stores.store.content_revision_now(), "fixture".into(), vec![document_mutation(1)], store::os_store::store_schema::HistoryLane::Document, app.stores.artifact_one_item_factory.as_ref(), None)
                    .unwrap_or_else(|rejected| panic!("artifact publication admitted: {}", rejected.into_owners().0));
                semio_plugin_testing_laws::with_authoring_identity!(|identity| app.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![document_mutation(9)], transaction: None }, &mut identity).await).expect("superseding document write");
                let mut publication = publication;
                assert!(receiving_turn(cx,source_grant,|receiving,body|app.stores.store.advance_apply_batch(&mut publication,body,grant,receiving)).0.is_err(), "the superseded document publication is rejected");
                PendingArtifactStorePublication::Artifact(publication)
            }
            "config" => {
                let publication = app
                    .stores.config_store
                    .begin_apply_batch(
                        operation,
                        app.stores.config_store.generation_now(),
                        app.stores.config_store.content_revision_now(),
                        "fixture".into(),
                        vec![config_mutation("first")],
                        store::os_store::store_schema::HistoryLane::Document,
                        app.stores.config_one_item_factory.as_ref(),
                        None,
                    )
                    .unwrap_or_else(|rejected| panic!("config publication admitted: {}", rejected.into_owners().0));
                semio_plugin_testing_laws::with_authoring_identity!(|identity| app.stores.config_store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![config_mutation("superseding")], transaction: None }, &mut identity).await).expect("superseding config write");
                let mut publication = publication;
                assert!(receiving_turn(cx,source_grant,|receiving,body|app.stores.config_store.advance_apply_batch(&mut publication,body,grant,receiving)).0.is_err(), "the superseded config publication is rejected");
                PendingArtifactStorePublication::Config(publication)
            }
            "draft" => {
                let publication = app
                    .stores.draft_store
                    .begin_apply_batch(
                        operation,
                        app.stores.draft_store.generation_now(),
                        app.stores.draft_store.content_revision_now(),
                        "fixture".into(),
                        vec![config_mutation("first")],
                        store::os_store::store_schema::HistoryLane::Document,
                        app.stores.draft_one_item_factory.as_ref(),
                        None,
                    )
                    .unwrap_or_else(|rejected| panic!("draft publication admitted: {}", rejected.into_owners().0));
                semio_plugin_testing_laws::with_authoring_identity!(|identity| app.stores.draft_store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![config_mutation("superseding")], transaction: None }, &mut identity).await).expect("superseding draft write");
                let mut publication = publication;
                assert!(receiving_turn(cx,source_grant,|receiving,body|app.stores.draft_store.advance_apply_batch(&mut publication,body,grant,receiving)).0.is_err(), "the superseded draft publication is rejected");
                PendingArtifactStorePublication::Draft(publication)
            }
            "presence" => {
                let generation = app.stores.presence_store.generation_now();
                let factory = app.stores.presence_one_item_factory.clone().expect("presence preparation factory");
                let retirement = app.stores.presence_local_root_retirement_factory.clone();
                let mut publication = app
                    .stores.presence_store
                    .begin_publish_one(operation, generation, ChangePublicationPresence { revision: 1 }.into(), Some(factory.as_ref()), retirement.clone())
                    .unwrap_or_else(|rejected| panic!("presence publication admitted: {}", rejected.into_owners().0));
                let mut superseding = app.stores.presence_store.begin_publish_one(operation, generation, ChangePublicationPresence { revision: 2 }.into(), Some(factory.as_ref()), retirement).expect("superseding presence publication admitted");
                publish_ephemeral(&mut superseding, grant, |publication,grant|{let(advance,retained)=receiving_turn(cx,source_grant,|receiving,_|app.stores.presence_store.advance_publish_one(publication,grant,receiving));let advance=advance.map_err(|error|format!("{error:?}"));if let Ok(advance)=&advance{paid(cx,retained,advance)}advance});
                superseding_owner = Some(PendingArtifactStorePublication::Presence(superseding));
                assert!(receiving_turn(cx,source_grant,|receiving,_|app.stores.presence_store.advance_publish_one(&mut publication,grant,receiving)).0.is_err(), "the superseded presence publication is rejected");
                PendingArtifactStorePublication::Presence(publication)
            }
            "transient" => {
                let generation = app.stores.transient_store.generation_now();
                let factory = app.stores.transient_one_item_factory.clone().expect("transient preparation factory");
                let retirement = app.stores.transient_local_root_retirement_factory.clone();
                let mut publication = app
                    .stores.transient_store
                    .begin_publish_one(operation, generation, ChangePublicationTransient { revision: 1 }.into(), Some(factory.as_ref()), retirement.clone())
                    .unwrap_or_else(|rejected| panic!("transient publication admitted: {}", rejected.into_owners().0));
                let mut superseding = app.stores.transient_store.begin_publish_one(operation, generation, ChangePublicationTransient { revision: 2 }.into(), Some(factory.as_ref()), retirement).expect("superseding transient publication admitted");
                publish_ephemeral(&mut superseding, grant, |publication,grant|{let(advance,retained)=receiving_turn(cx,source_grant,|receiving,_|app.stores.transient_store.advance_publish_one(publication,grant,receiving));let advance=advance.map_err(|error|format!("{error:?}"));if let Ok(advance)=&advance{paid(cx,retained,advance)}advance});
                superseding_owner = Some(PendingArtifactStorePublication::Transient(superseding));
                assert!(receiving_turn(cx,source_grant,|receiving,_|app.stores.transient_store.advance_publish_one(&mut publication,grant,receiving)).0.is_err(), "the superseded transient publication is rejected");
                PendingArtifactStorePublication::Transient(publication)
            }
            "windowConfig" => {
                use store::os_store::one_item::ArtifactStoreOneItemGrant;
                use store::os_store::one_item_publication::ArtifactStoreOneItemAdvance;
                let mutation = |value: &str| WindowConfigMutation::of::<RetirementWindowConfigOwner>("publication-retirement-window-left", config_mutation(value));
                let preparation = semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy().preparation;
                let mut publication = admit_window_config_publication(&mut app.stores.window_config_store, operation, &window_config_authority, mutation("first"), preparation, cx);
                let mut superseding = admit_window_config_publication(&mut app.stores.window_config_store, operation, &window_config_authority, mutation("superseding"), preparation, cx);
                let source_grant = cx.retained_grant();
                let ownership = app.stores.window_config_store.admit_store_batch(superseding.as_mut(), preparation).expect("superseding window Store accepts the original authority").expect("fixture preparation funds the Store constructor");
                cx.consume_retained(ownership).expect("the fixture pays the original Store frame");
                let mut published = false;
                for _ in 0..4_096 {
                    semio_plugin_testing_laws::artifact_app_laws::fixture_renew_turn(cx, semio_plugin_testing_caller::OriginalFixtureCaller::turn_fuel(), source_grant).unwrap();
                    let retained = cx.retained_grant(); let body = retained.restricted_by(preparation);
                    let turn_ceiling = cx.original_turn_ceiling().0;
                    let mut scope = None;
                    let mut advance = None;
                    if !cx.with_native_receiving(&mut scope, |receiving, _| {
                        advance = Some(app.stores.window_config_store.advance(superseding.as_mut(), body.maximum_copy_bytes, ArtifactStoreOneItemGrant::from_retained(body), turn_ceiling, receiving));
                        Ok(())
                    }).expect("superseding window config receives its native Store turn") {
                        continue;
                    }
                    let scope = scope.expect("original window receiving scope");
                    assert!(scope.source_refusal.is_none() && scope.call.is_ok());
                    let advance = advance.expect("original window Store step").expect("superseding window config advances");
                    let ownership = match &advance {
                        ArtifactStoreOneItemAdvance::PreparationProgress(_, ownership) | ArtifactStoreOneItemAdvance::Published(_, ownership) => *ownership,
                        _ => Default::default(),
                    };
                    cx.consume_receiving_retained(retained, ownership).expect("the fixture pays the window Store receipt");
                    if matches!(advance, ArtifactStoreOneItemAdvance::Published(_, _)) {
                        assert!(superseding.acknowledge());
                        published = true;
                        break;
                    }
                }
                assert!(published, "the superseding WindowConfig publication reaches the Store");
                superseding_owner = Some(PendingArtifactStorePublication::WindowConfig(superseding));
                assert!(app.stores.window_config_store.admit_store_batch(publication.as_mut(), preparation).is_err(), "the superseded window config publication is rejected");
                PendingArtifactStorePublication::WindowConfig(publication)
            }
            "windowTransient" => {
                let mutation = |revision| WindowTransientMutation::of::<RetirementWindowTransientOwner>("publication-retirement-window-left", ChangePublicationTransient { revision }.into());
                let mut publication = app.stores.window_transient_store.begin(operation, &window_transient_authority, mutation(11)).expect("window transient publication admitted");
                let mut superseding = app.stores.window_transient_store.begin(operation, &window_transient_authority, mutation(12)).expect("superseding window transient publication admitted");
                for _ in 0..4_096 {
                    if matches!({let(advance,retained)=receiving_turn(cx,source_grant,|receiving,_|app.stores.window_transient_store.advance(superseding.as_mut(),grant,receiving));let advance=advance.expect("superseding window transient advances");paid(cx,retained,&advance);advance}, store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_, _)) {
                        assert!(superseding.acknowledge());
                        break;
                    }
                }
                superseding_owner = Some(PendingArtifactStorePublication::WindowTransient(superseding));
                assert!(receiving_turn(cx,source_grant,|receiving,_|app.stores.window_transient_store.advance(publication.as_mut(),grant,receiving)).0.is_err(), "the superseded window transient publication is rejected");
                PendingArtifactStorePublication::WindowTransient(publication)
            }
            other => panic!("fixture declares an unknown publication lane {other}"),
        };
        let retiring_turns = drive_rejected_retirement(&mut app,pending,row,cx).await;
        assert!(retiring_turns >= minimum_turns, "{} drained its rejection over {retiring_turns} incomplete turns, every one of which used to be a fault", row["id"]);
        assert!(app.tools.tool_operations.get(1).is_some_and(|owner|owner.pending_artifact_publication.is_none()), "{} retired terminal-empty", row["id"]);
        if let Some(mut owner) = superseding_owner {
            retire_accepted(&mut owner, grant);
        }
    }
    drop((window_config_authority, window_transient_authority));
    close_registered_fixture_app(&mut app, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(),cx).expect("original fixture terminal close");

    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original caller paid terminal retirement");result
}

/// 🔁️ The authority captured at admission is now stale by construction, which is exactly why the
/// window-transient emission branch refreshes it before it begins.
#[semio_framework_async_macros::async_test]
async fn window_transient_re_begin_needs_the_refreshed_live_generation() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original caller policy admission");let mut original_context=original_caller.context();let cx=&mut original_context;let source_grant=cx.retained_grant();let result=async{
    let fixture = fixture();
    let grant = grant(&fixture);
    let expected = fixture["windowTransientReBegin"].clone();
    assert_eq!(expected["windowKindId"], RETIREMENT_WINDOW_KIND);
    let window_id = expected["windowId"].as_str().expect("fixture window id");
    let operation = semio_framework_job::OperationId(2);
    let mut app = semio_plugin_testing_laws::artifact_app_laws::new_app::<RetirementApp>(protocol::ActorId("fixture".into()), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity()).await;
    let view = retirement_view();
    let mut authority = app.stores.window_transient_store.capture(Some(&view)).expect("window transient capture").expect("registered window transient owner");
    let captured_generation = authority.generation;
    let mutation = |revision| WindowTransientMutation::of::<RetirementWindowTransientOwner>(window_id, ChangePublicationTransient { revision }.into());

    let mut rejected = app.stores.window_transient_store.begin(operation, &authority, mutation(expected["capturedRevision"].as_u64().expect("captured revision"))).expect("captured authority admits its first publication");
    let mut superseding = app.stores.window_transient_store.begin(operation, &authority, mutation(expected["supersedingRevision"].as_u64().expect("superseding revision"))).expect("superseding publication admitted");
    assert!(superseding.request_committed_read());
    assert!(superseding.committed_read().is_none());
    for _ in 0..4_096 {
        if matches!({let(advance,retained)=receiving_turn(cx,source_grant,|receiving,_|app.stores.window_transient_store.advance(superseding.as_mut(),grant,receiving));let advance=advance.expect("superseding window transient advances");paid(cx,retained,&advance);advance}, store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_, _)) {
            let read=superseding.committed_read().expect("accepted publication owns its exact root");
            assert_eq!(read.operation(),operation);
            assert_eq!(read.window_id(),window_id);
            assert_eq!(read.window_kind_id(),RETIREMENT_WINDOW_KIND);
            assert_eq!(read.get::<RetirementWindowTransientOwner>().unwrap().revision,expected["supersedingRevision"].as_u64().unwrap());
            assert_eq!(superseding.committed_text_selection().unwrap().unwrap().start,expected["supersedingRevision"].as_u64().unwrap());
            assert_eq!(read.receipt().generation_after,read.receipt().generation_before+1);
            assert!(superseding.acknowledge());
            assert!(superseding.committed_read().is_none());
            break;
        }
    }
    superseding.begin_close();
    for _ in 0..4_096 {
        if matches!(driven(grant.retained_grant(),|effect|superseding.close_step(grant.retained_grant().maximum_copy_bytes,effect)).result.expect("superseding window transient retires"),semio_framework_value::retained_clone::RetainedCloneStep::Complete(_)) {
            break;
        }
    }
    assert!(superseding.terminal_is_empty());
    assert!(receiving_turn(cx,source_grant,|receiving,_|app.stores.window_transient_store.advance(rejected.as_mut(),grant,receiving)).0.is_err());

    let mut pending = PendingArtifactStorePublication::<RetirementApp>::WindowTransient(rejected);
    let row = fixture["lanes"].as_array().expect("fixture lanes").iter().find(|row| row["id"] == "windowTransient").expect("window transient row").clone();
    let turns = drive_rejected_retirement(&mut app,pending,&row,cx).await;
    assert!(app.tools.tool_operations.get(1).is_some_and(|owner|owner.pending_artifact_publication.is_none()));

    let stale = app.stores.window_transient_store.begin(operation, &authority, mutation(expected["rejectedRevision"].as_u64().expect("rejected revision")));
    assert_eq!(stale.is_ok(), expected["staleAuthorityBeginAccepted"].as_bool().expect("stale begin expectation"));
    drop(stale);
    let mut refreshed=false;
    for _ in 0..4096 {
        let demand=app.stores.window_transient_store.refresh_demands(&authority,512).expect("original refresh demand");
        let turn=granted(demand);
        let step=funded(turn,|effect|app.stores.window_transient_store.refresh(&mut authority,effect)).0.expect("window transient authority refreshes onto the live generation");
        let progress=match step { semio_plugin_window_config_mutation::refresh::WindowAuthorityRefreshStep::Pending(progress)=>progress, semio_plugin_window_config_mutation::refresh::WindowAuthorityRefreshStep::Ready(progress)=>{refreshed=true;progress} };
        assert!(progress.fits(turn));
        if refreshed {break;}
    }
    assert!(refreshed,"original authority completes only after funded displaced snapshot capture");
    assert_eq!(authority.generation > captured_generation, expected["refreshedGenerationExceedsCaptured"].as_bool().expect("refreshed generation expectation"));
    let mut re_begun = app.stores.window_transient_store.begin(operation, &authority, mutation(expected["reBeginRevision"].as_u64().expect("re-begin revision"))).expect("refreshed authority admits a new publication");
    assert!(expected["refreshedAuthorityBeginAccepted"].as_bool().expect("refreshed begin expectation"));
    for _ in 0..4_096 {
        if matches!({let(advance,retained)=receiving_turn(cx,source_grant,|receiving,_|app.stores.window_transient_store.advance(re_begun.as_mut(),grant,receiving));let advance=advance.expect("re-begun window transient advances");paid(cx,retained,&advance);advance}, store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_, _)) {
            assert!(re_begun.acknowledge());
            break;
        }
    }
    re_begun.begin_close();
    for _ in 0..4_096 {
        if matches!(driven(grant.retained_grant(),|effect|re_begun.close_step(grant.retained_grant().maximum_copy_bytes,effect)).result.expect("re-begun window transient retires"),semio_framework_value::retained_clone::RetainedCloneStep::Complete(_)) {
            break;
        }
    }
    assert!(re_begun.terminal_is_empty());
    drop(authority);
    eprintln!("window transient retired a rejected authority over {turns} Ok turns, refused a stale re-begin, and admitted the refreshed one at generation {}", app.stores.window_transient_store.capture(Some(&view)).unwrap().unwrap().generation);
    close_registered_fixture_app(&mut app, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(),cx).expect("original fixture terminal close");

    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original caller paid terminal retirement");result
}

/// 🫧️ LAW: a window-transient emission the registry refuses is never dropped. The typed-operation unit hands the
/// refusal back as its typed fault and keeps the mutation on the operation's emit, so the ladder retries it and a
/// deterministic refusal ends the operation with that fault — never a silent success with the window transient lost
/// (the refusal used to consume the mutation, and the retry then completed without it).
#[semio_framework_async_macros::async_test]
async fn a_refused_window_transient_emission_keeps_its_mutation_and_faults() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original caller policy admission");let mut original_context=original_caller.context();let cx=&mut original_context;let source_grant=cx.retained_grant();let result=async{
    let mut app = semio_plugin_testing_laws::artifact_app_laws::new_app::<RetirementApp>(protocol::ActorId("fixture".into()), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity()).await;
    let authority = app.stores.window_transient_store.capture(Some(&retirement_view())).expect("window transient capture").expect("registered window transient owner");
    let generation = authority.generation;
    let revision = app.stores.store.content_revision_now();
    let operation = semio_framework_job::Operation::new(
        semio_framework_job::allocate_operation_id(),
        semio_framework_job::RevisionId(u64::from_be_bytes(revision[..8].try_into().expect("revision lane width"))),
        semio_framework_job::Generation(app.stores.store.generation_now()),
        17,
    );
    let lease = retirement_lease(&mut app,semio_plugin_operation::ToolOperationKey { app_instance_id: 7, document: semio_plugin_operation::ArtifactDocumentAuthority(7), operation_id: operation.operation, base_revision: operation.base_revision, generation: operation.generation },cx);
    let misaddressed = WindowTransientMutation::of::<RetirementWindowTransientOwner>("publication-retirement-window-right", ChangePublicationTransient { revision: 3 }.into());
    let mut mounted = semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation::<RetirementApp> {
        mounted_origin:None,source_identity:semio_framework_job::OriginalSourceBinding::borrow(cx),original_emission_caller:None,original_emission_decoder:None,original_emission_body:None,
        verb: "setTransient".into(),
        meta: semio_plugin_decl_emission::ActionMeta { expected_document_revision:None, actor: "fixture".into(), instance_id: 7, view_state: Some(semio_plugin_testing_laws::receive_view_fixture(retirement_view(), semio_plugin_testing_laws::OriginalWorkFixture::stock())) },
        operation,
        document_incarnation: None, genesis_committed_incarnation: None, archive_committed_incarnation: None, canonical_revision: revision,
        artifact_generation: operation.generation.0,
        config_generation: 0,
        draft_generation: 0,
        presence_generation: 0,
        transient_generation: 0,
        window_config_authority: None,
        window_transient_authority: Some(authority),
        publication_lanes: &[semio_plugin_decl_app::tool_contract::ArtifactToolPublicationLane::WindowTransient], contract: Some(semio_framework::ToolExecutionContract::bounded_first_step(1 << 20, 1 << 20, 1 << 20, 1 << 20, 7_999)),
        session: None,
        session_rejected: None,producer_source:None,producer_request:None,producer_request_retirement:None,
        reserved_producer: None, reserved_construction: Default::default(), completion: None,
        completion_retirement:None,publication_retirement:None,output_retirement:None,raw_input: None,
        output_chunks: None,
        cancellation_lease: Some(lease),
        identity: None, identity_progress: semio_framework_value::native_encoding::NativeEncodeProgress { completed: 0, total: 0, owned_bytes: 0 },
        worker_semantic_pending: false, worker_outcome_pending: false, original_read_wake: None, original_read_wake_retirement: None, retain_composed_result: false, worker_fault_capture: None,
        terminal_seen: true, worker_resume_pending: false,
        publication: Some(semio_plugin_decl_app::tool_contract::ArtifactToolCompletionValue::Emit(Ok(semio_plugin_decl_emission::Emit::default()), semio_plugin_decl_app::app_emission::EphemeralEmit { window_transient: vec![misaddressed], ..Default::default() })),
        tool_stage:semio_plugin_retained_command_operation::typed_operation::OriginalToolSettlementStage::Complete,tool_press_result:None,pending_artifact_publication:None,publication_failure:Default::default(), pending_stream_abort:None,stream_abort_resident:Default::default(), stream_abort_completed:false, pending_publication_outcome:PendingPublicationOutcome::new(),pending_window_config_receipt:None,cancellation_retirement:None,
        pending_child_publication: None,
        owned_child_group: None,
        owned_child_committed: false,
        owned_child_result_pending: false, admission_generation: operation.generation.0, picker_custody: false, outbound_binding: None, committed_witness: None,
        parent_run_authority:None,captured_child_content: Some(semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage::from_cold(semio_plugin_decl_views::child_view::ChildContentView::EMPTY)),
        captured_child_content_generation: 0,
        page_publication:semio_plugin_retained_command_operation::typed_operation::MountedPagePublication::new(),result_page:None, diagnostics:None,
        result_page_presented: false,
        result_sequence: 0,
        publication_progress: 0,
        publication_checkpoint: None, publication_ownership_progress: None, original_retirement_receipt: None, publication_recovery_scope: None, actor_capture: None,actor_capture_pending:semio_plugin_mounted_owner::actor_capture::ActorCapture::new(),
        publication_stall_streak: 0,
        ui_pending: true,
        progress: None,
        progress_pending: false,
        user_cancel_requested: false,
        published_artifact: false,
        published_config: false,
        published_window_config: false,
        command_logged: false,
        interaction_revalidated: false, ordinary_serial: false,
        terminal_fault: None,
        retained_close_fault: None,retained_close_fault_retirement:None,retained_close_fault_refusal:None,
        stage: semio_plugin_composition_publication::MountedTypedCommandFullOperationStage::Publishing,
    };
    for attempt in 0..3 {
        let refused = publish_retirement_unit(&mut app, &mut mounted,cx).expect_err("a misaddressed window transient is refused");
        let semio_plugin_ownership::bounded_ownership::PluginLifecyclePrimary::Fault(ref fault)=refused.primary else {panic!("expected original registry fault")};
        assert_eq!(fault.code.0, "window-transient.address", "attempt {attempt}: the refusal is the registry's typed fault");
        let mut refused=Some(refused);let mut refusal_cursor=None;
        let retired=artifact_app_laws::retire_fixture_owned(&mut refused,&mut refusal_cursor,artifact_app_laws::fixture_mounted_policy().close,cx).expect("original registry refusal retirement");
        assert!(retired&&refused.is_none()&&refusal_cursor.is_none(),"original registry failure reaches physical terminal retirement");
        let Some(semio_plugin_decl_app::tool_contract::ArtifactToolCompletionValue::Emit(Ok(_), ephemeral)) = mounted.publication.as_ref() else { panic!("the emit stays installed") };
        assert_eq!(ephemeral.window_transient.iter().map(WindowTransientMutation::window_id).collect::<Vec<_>>(), ["publication-retirement-window-right"], "attempt {attempt}: the refused mutation is kept, never dropped");
        assert!(mounted.pending_artifact_publication.is_none() && mounted.result_page.is_none(), "attempt {attempt}: nothing was published or answered");
    }
    assert_eq!(app.stores.window_transient_store.capture(Some(&retirement_view())).expect("capture").expect("owner").generation, generation, "the window transient never moved");
    app.tools.tool_operations.insert_admitted(operation.operation.0,Box::new(mounted));
    close_registered_fixture_app(&mut app, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(),cx).expect("original fixture terminal close");

    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original caller paid terminal retirement");result
}

#[test]
fn typed_genesis_completion_preserves_the_exact_owner_under_refusals() {
    use semio_plugin_decl_app::{completion_retirement::OriginalCompletionBirth, tool_contract::ArtifactToolCompletionValue};
    use semio_plugin_testing_caller::OriginalWorkFixture as Caller;
    use store::os_vcs::io::binary::genesis::AdmittedArtifactGenesis;

    let vectors: serde_json::Value = serde_json::from_str(include_str!("genesis-handoff.json")).unwrap();
    let bytes = vectors["pack"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect::<Vec<_>>();
    let mut caller = Caller::new();
    let mut other = Caller::with_identity(semio_framework_job::OperationId(615),semio_framework_job::Generation(77));
    let grant = Caller::stock();
    let mut completion = None;
    let mut birth = OriginalCompletionBirth::<RetirementApp>::default();
    for _ in 0..128 {
        if caller.turn(grant,|cx|birth.advance(&mut completion,cx)).unwrap() { break; }
    }
    let completion=completion.expect("original completion birth");
    let mut source=Some(AdmittedArtifactGenesis::from_decoded_pack(TestSnapshot::default(),bytes.clone()));
    let original=std::ptr::from_ref(source.as_ref().unwrap().pack());
    let mut accepted=None;
    for turn in vectors["turns"].as_array().unwrap() {
        let label=turn["action"].as_str().unwrap();
        let step=if label=="unfunded" {
            caller.turn(semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..grant},|cx|crate::retained_command::ArtifactGenesisPublication::for_mounted(&completion).publish(&mut source,cx))
        }else if label=="busy" {
            caller.turn(grant,|cx|completion.with_busy_test_lock(||crate::retained_command::ArtifactGenesisPublication::for_mounted(&completion).publish(&mut source,cx)))
        }else if label=="wrong-source" {
            other.turn(grant,|cx|crate::retained_command::ArtifactGenesisPublication::for_mounted(&completion).publish(&mut source,cx))
        }else if label=="publish" {
            let result=caller.turn(grant,|cx|{let mut lane=crate::retained_command::ArtifactGenesisPublication::for_mounted(&completion);let moved=lane.publish(&mut source,cx)?;assert_eq!(lane.published(),moved);Ok(moved)});
            assert!(completion.take_emit().is_err(),"unsupported lane did not consume the genesis");
            let Some(ArtifactToolCompletionValue::Genesis(Some(moved),None))=completion.take().unwrap() else {panic!("typed genesis output missing")};
            assert_eq!(std::ptr::from_ref(moved.pack()),original);
            accepted=Some(moved);
            result
        }else if label=="duplicate-after-take" {
            source=Some(AdmittedArtifactGenesis::from_decoded_pack(TestSnapshot::default(),bytes.clone()));
            caller.turn(grant,|cx|crate::retained_command::ArtifactGenesisPublication::for_mounted(&completion).publish(&mut source,cx))
        }else{panic!("unknown turn {label}")};
        assert_eq!(step.is_err(),turn["refused"].as_bool().unwrap(),"{label}");
        assert_eq!(step.ok()==Some(true),turn["moved"].as_bool().unwrap(),"{label}");
        assert_eq!(source.is_some(),!turn["moved"].as_bool().unwrap(),"{label}");
    }
    assert!(completion.take().unwrap().is_none());
    caller.retire_owned(accepted.take().unwrap(),grant);
    caller.retire_owned(source.take().unwrap(),grant);
    for _ in 0..128 {
        if birth.terminal_is_empty(){break}
        caller.turn(grant,|cx|birth.close_step(cx)).unwrap();
    }
    assert!(birth.terminal_is_empty());
}

#[test]
fn typed_archive_media_completion_keeps_its_original_source_and_allocation() {
    use semio_plugin_decl_app::{completion_retirement::OriginalCompletionBirth, tool_contract::ArtifactToolCompletionValue};
    use semio_plugin_testing_caller::OriginalWorkFixture as Caller;
    use semio_framework::{Media, MediaClass, MediaForm, MediaPayload, MediaType};
    let law: serde_json::Value = serde_json::from_str(include_str!("genesis-handoff.json")).unwrap();
    let bytes = law["pack"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect::<Vec<_>>();
    let media = || Media { media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Value }, payload: MediaPayload::Intrinsic { schema: "spatial.modelspace".into(), value: semio_framework_value::DslValue::Bytes(bytes.clone()) } };
    let mut caller = Caller::new();
    let mut foreign = Caller::with_identity(semio_framework_job::OperationId(991), semio_framework_job::Generation(17));
    let grant = Caller::stock();
    let mut completion = None;
    let mut birth = OriginalCompletionBirth::<RetirementApp>::default();
    for _ in 0..128 { if caller.turn(grant, |cx| birth.advance(&mut completion, cx)).unwrap() { break; } }
    let completion = completion.expect("funded original completion");
    let mut source = Some(("spatial:in".to_owned(), media()));
    let ptr = match &source.as_ref().unwrap().1.payload { MediaPayload::Intrinsic { value: semio_framework_value::DslValue::Bytes(bytes), .. } => bytes.as_ptr(), _ => unreachable!() };
    let mut published = false;
    assert!(!caller.turn(semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: 0, ..grant }, |cx| completion.complete_archive_media_original(&mut source, &mut published, cx)).unwrap());
    assert!(!caller.turn(grant, |cx| completion.with_busy_test_lock(|| completion.complete_archive_media_original(&mut source, &mut published, cx))).unwrap());
    assert!(foreign.turn(grant, |cx| completion.complete_archive_media_original(&mut source, &mut published, cx)).is_err());
    assert!(caller.turn(grant, |cx| completion.complete_archive_media_original(&mut source, &mut published, cx)).unwrap());
    let Some(ArtifactToolCompletionValue::ArchiveMedia(Some((port, moved)), None, None)) = completion.take().unwrap() else { panic!("archive completion must retain its actual media") };
    assert_eq!(port, "spatial:in");
    caller.retire_owned(port, grant);
    let moved_ptr = match &moved.payload { MediaPayload::Intrinsic { value: semio_framework_value::DslValue::Bytes(bytes), .. } => bytes.as_ptr(), _ => unreachable!() };
    assert_eq!(moved_ptr, ptr);
    assert!(source.is_none());
    source = Some(("spatial:in".to_owned(), media()));
    published = false;
    assert!(caller.turn(grant, |cx| completion.complete_archive_media_original(&mut source, &mut published, cx)).is_err());
    caller.retire_owned(moved, grant);
    caller.retire_owned(source.take().unwrap(), grant);
    for _ in 0..128 { if birth.terminal_is_empty() { break; } caller.turn(grant, |cx| birth.close_step(cx)).unwrap(); }
    assert!(birth.terminal_is_empty());
}

#[semio_framework_async_macros::async_test]
async fn typed_genesis_replacement_refusal_keeps_the_live_frontier_and_original_bytes() {
    use semio_plugin_testing_caller::OriginalWorkFixture as Caller;
    use store::os_vcs::io::binary::genesis::AdmittedArtifactGenesis;

    let vectors: serde_json::Value = serde_json::from_str(include_str!("genesis-handoff.json")).unwrap();
    let mut app = artifact_app_laws::new_app::<RetirementApp>(protocol::ActorId("fixture".into()),artifact_app_laws::fixture_mounted_policy(),&mut artifact_app_laws::fixture_identity()).await;
    let frontier=(app.stores.store.generation_now(),app.stores.store.content_revision_now());
    let body=vectors["pack"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect();
    let mut genesis=Some(AdmittedArtifactGenesis::from_decoded_pack(TestSnapshot::default(),body));
    let original=std::ptr::from_ref(genesis.as_ref().unwrap().pack());
    let mut caller=Caller::new();
    let grant=Caller::stock();
    for case in vectors["mountedRefusals"].as_array().unwrap() {
        let stale=case["stale"].as_bool().unwrap();
        let expected=if stale {(frontier.0+1,frontier.1)}else{frontier};
        let supplied=semio_framework_value::RetainedCloneGrant{maximum_capacity_bytes:0,..grant};
        let result=caller.turn(supplied,|cx|{
            app.ingest.begin_original_genesis_replacement(&app.stores,&app.child_composition,&mut genesis,cx.operation(),expected,cx)
        });
        assert_eq!(result.is_err(),case["refused"].as_bool().unwrap());
        assert!(result.ok().flatten().is_none());
        assert_eq!(std::ptr::from_ref(genesis.as_ref().unwrap().pack()),original);
        assert_eq!((app.stores.store.generation_now(),app.stores.store.content_revision_now()),frontier);
    }
    let interactive=artifact_app_laws::fixture_mounted_policy().maintenance;
    let handle=caller.turn(interactive,|cx|{
        app.ingest.begin_original_genesis_replacement(&app.stores,&app.child_composition,&mut genesis,cx.operation(),frontier,cx)
    }).unwrap().expect("interactive grant admits an exact replacement shell");
    assert!(genesis.is_none());
    let expected=vectors["orphanedReplacement"].as_str().unwrap();
    for _ in 0..512 {
        if format!("{:?}",app.ingest.poll_artifact_store_replacement(handle))==expected {break}
        caller.turn(interactive,|cx|app.ladder_ctx().drive_store_replacement_jobs(cx,interactive,false).map_err(Into::into)).unwrap();
    }
    assert_eq!(format!("{:?}",app.ingest.poll_artifact_store_replacement(handle)),expected);
    assert!(app.ingest.acknowledge_artifact_store_replacement(handle).unwrap());
    assert_eq!((app.stores.store.generation_now(),app.stores.store.content_revision_now()),frontier);
    caller.turn(grant,|cx|{close_registered_fixture_app(&mut app,artifact_app_laws::fixture_mounted_policy(),cx).expect("terminal fixture close");Ok(())}).unwrap();
}

/// 🕊️ Publication A begins, B begins on the same generation and commits, then A advances through the typed-operation unit: the actor stays alive and A starts again on the new generation. An older B leaves A owed and A publishes; a newer B of the same kind stays the last position. Both ephemeral lanes, both orders.
#[semio_framework_async_macros::async_test]
async fn an_overtaken_publication_advances_through_the_unit_without_ending_the_actor() {
    macro_rules! overtaken {
        ($lane:ident, $store:ident, $factory:ident, $retirement:ident, $mutation:ident, $field:ident, $($read:tt)+) => {
            for newer_winner in [false, true] {
                let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original caller policy admission");let mut original_context=original_caller.context();let cx=&mut original_context;let source_grant=cx.retained_grant();let result=async{
                let fixture = fixture();
                let grant = grant(&fixture);
                let policy = artifact_app_laws::fixture_mounted_policy();
                let mut app = artifact_app_laws::new_app::<RetirementApp>(protocol::ActorId("fixture".into()), policy, &mut artifact_app_laws::fixture_identity()).await;
                let factory = app.stores.$factory.clone().expect("ephemeral preparation factory");
                let retirement = app.stores.$retirement.clone();
                let start = app.stores.$store.generation_now();
                let winner_operation = semio_framework_job::OperationId(if newer_winner { 2 } else { 0 });
                let loser = app.stores.$store.begin_publish_one(semio_framework_job::OperationId(1), start, $mutation { revision: 1 }.into(), Some(factory.as_ref()), retirement.clone()).unwrap_or_else(|rejected| panic!("publication admitted: {}", rejected.into_owners().0));
                let mut winner = app.stores.$store.begin_publish_one(winner_operation, start, $mutation { revision: 2 }.into(), Some(factory.as_ref()), retirement).unwrap_or_else(|rejected| panic!("publication admitted: {}", rejected.into_owners().0));
                let mut mounted = mounted_rejection(&mut app, PendingArtifactStorePublication::$lane(loser), cx);
                mounted.publication_lanes = &[semio_plugin_decl_app::tool_contract::ArtifactToolPublicationLane::$lane];
                mounted.publication = Some(semio_plugin_decl_app::tool_contract::ArtifactToolCompletionValue::Emit(Ok(semio_plugin_decl_emission::Emit::default()), semio_plugin_decl_app::app_emission::EphemeralEmit { $field: vec![$mutation { revision: 1 }.into()], ..Default::default() }));
                publish_ephemeral(&mut winner, grant, |publication,grant|{let(advance,retained)=receiving_turn(cx,source_grant,|receiving,_|app.stores.$store.advance_publish_one(publication,grant,receiving));let advance=advance.map_err(|error|format!("{error:?}"));if let Ok(advance)=&advance{paid(cx,retained,advance)}advance});
                app.stores.$store.record_published(winner_operation, &$mutation { revision: 2 }.into());
                for _ in 0..8192 {
                    publish_retirement_unit(&mut app, &mut mounted, cx).expect("an overtaken publication never ends the actor");
                    if mounted.result_page.is_some() { break; }
                }
                assert!(mounted.terminal_fault.is_none());
                assert_eq!(app.stores.$store.generation_now(), start + if newer_winner { 1 } else { 2 });
                assert_eq!(app.stores.$store.$($read)+.revision, if newer_winner { 2 } else { 1 });
                let mut page = artifact_app_laws::present_fixture_mounted_page(&mut mounted, policy.preparation, cx).expect("financed public projection").expect("the operation answers");
                assert_ne!(page.lane, semio_plugin_decl_app::tool_contract::TypedOperationResultLane::Fault);
                assert!(mounted.acknowledge_result_page(artifact_app_laws::close_fixture_result_page(&mut page, policy.close, cx).expect("original page closes")).unwrap());
                assert!(artifact_app_laws::retire_fixture_acknowledged_mounted_page(&mut mounted, policy.close, cx).expect("financed public producer retirement"));
                mounted.stage = semio_plugin_composition_publication::MountedTypedCommandFullOperationStage::Retiring;
                app.tools.tool_operations.insert_admitted(1, Box::new(mounted));
                retire_accepted(&mut PendingArtifactStorePublication::$lane(winner), grant);
                close_registered_fixture_app(&mut app, policy, cx).expect("original fixture terminal close");
                }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original caller paid terminal retirement");result
            }
        };
    }
    overtaken!(Presence, presence_store, presence_one_item_factory, presence_local_root_retirement_factory, ChangePublicationPresence, presence, local());
    overtaken!(Transient, transient_store, transient_one_item_factory, transient_local_root_retirement_factory, ChangePublicationTransient, transient, current().await);
}

/// 🕊️ An overtaken cursor publication ends quietly, however often it happens: it is withdrawn without a fault, starts again on the current generation and the last position wins, while only a later operation's commit of the same kind makes it obsolete; every withdrawn owner retires.
#[semio_framework_async_macros::async_test]
async fn an_overtaken_publication_is_withdrawn_and_the_last_position_wins() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original caller policy admission");let mut original_context=original_caller.context();let cx=&mut original_context;let source_grant=cx.retained_grant();let result=async{
    let fixture = fixture();
    let grant = grant(&fixture);
    let policy = semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
    let mut app = semio_plugin_testing_laws::artifact_app_laws::new_app::<RetirementApp>(protocol::ActorId("fixture".into()), policy, &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity()).await;
    let factory = app.stores.presence_one_item_factory.clone().expect("presence preparation factory");
    let retirement = app.stores.presence_local_root_retirement_factory.clone();
    let (older, latest) = (semio_framework_job::OperationId(1), semio_framework_job::OperationId(2));
    let begin = |app: &semio_plugin_instance_app::VcsArtifactApp<RetirementApp>, operation, revision| app.stores.presence_store.begin_publish_one(operation, app.stores.presence_store.generation_now(), ChangePublicationPresence { revision }.into(), Some(factory.as_ref()), retirement.clone()).unwrap_or_else(|rejected| panic!("presence publication admitted: {}", rejected.into_owners().0));
    let mut pending = begin(&app, latest, 9);
    let mut winners = Vec::new();
    for revision in [1, 2] {
        let mut winner = begin(&app, older, revision);
        publish_ephemeral(&mut winner, grant, |publication,grant|{let(advance,retained)=receiving_turn(cx,source_grant,|receiving,_|app.stores.presence_store.advance_publish_one(publication,grant,receiving));let advance=advance.map_err(|error|format!("{error:?}"));if let Ok(advance)=&advance{paid(cx,retained,advance)}advance});
        winners.push(PendingArtifactStorePublication::Presence(winner));
        app.stores.presence_store.record_published(older, &ChangePublicationPresence { revision }.into());
        assert!(!app.stores.presence_store.supersedes(latest, &ChangePublicationPresence { revision: 9 }.into()), "an older winner leaves the latest position owed");
        assert!(app.stores.presence_store.withdraw_overtaken(&mut pending));
        assert!(!app.stores.presence_store.withdraw_overtaken(&mut pending), "a withdrawn publication is withdrawn once");
        assert!(pending.fault().is_none());
        let withdrawn = std::mem::replace(&mut pending, begin(&app, latest, 9));
        winners.push(PendingArtifactStorePublication::Presence(withdrawn));
    }
    assert!(!app.stores.presence_store.withdraw_overtaken(&mut pending), "a current publication stays");
    publish_ephemeral(&mut pending, grant, |publication,grant|{let(advance,retained)=receiving_turn(cx,source_grant,|receiving,_|app.stores.presence_store.advance_publish_one(publication,grant,receiving));let advance=advance.map_err(|error|format!("{error:?}"));if let Ok(advance)=&advance{paid(cx,retained,advance)}advance});
    assert_eq!(app.stores.presence_store.local().revision, 9);
    app.stores.presence_store.record_published(latest, &ChangePublicationPresence { revision: 9 }.into());
    assert!(app.stores.presence_store.supersedes(older, &ChangePublicationPresence { revision: 1 }.into()));
    assert!(!app.stores.presence_store.supersedes(latest, &ChangePublicationPresence { revision: 9 }.into()));
    winners.push(PendingArtifactStorePublication::Presence(pending));
    for mut owner in winners.into_iter().rev() {
        retire_accepted(&mut owner, grant);
    }
    close_registered_fixture_app(&mut app, policy, cx).expect("original fixture terminal close");
    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original caller paid terminal retirement");result
}
