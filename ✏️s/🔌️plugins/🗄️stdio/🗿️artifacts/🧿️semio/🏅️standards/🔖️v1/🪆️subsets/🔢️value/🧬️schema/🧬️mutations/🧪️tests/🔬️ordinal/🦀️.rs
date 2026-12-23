//! 🧪️ The declared Value member opens actual ordinal Pack records under its original Source.
use semio_framework_artifact_reference::{ArtifactDialect,ArtifactRef};
use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller};
use semio_framework_os_store_member_open::MemberOpenRequest;
use semio_framework_value::{DslValue,ErasedSnapshotRetirement,FromValue,ToValue,RetainedCloneGrant,RetainedWorkPoll};
use semio_framework_value::retirement::{RetireOwned,controlled::ControlledRetirement};
use semio_os_store_engine_owners::lifted_operation::{MemberSnapshotOpenOperation,MemberSnapshotOpenStep};
use semio_os_store_owned_schema_decode::{OwnedSchemaDecodeCredits,OwnedSchemaDecodePage,OwnedSchemaDecodePages,OWNED_SCHEMA_DECODE_PAGE_BYTES};
use semio_s_artifact_stdio_semio_base::SemioMemberStoreProducer;
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValueSnapshot;
use semio_s_artifact_stdio_semio_value_mutations::schema::mutations::SemioValueMutation;
use semio_os_kernel::os_store::document_store_owners::MemberStoreProducer;
use pack::snapshot::ArtifactPack;

type ValueOpen = <SemioMemberStoreProducer<SemioValueSnapshot,SemioValueMutation> as MemberStoreProducer<SemioValueSnapshot,SemioValueMutation>>::SnapshotOpen;
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<20,maximum_depth:4096}}
fn request(bytes:&[u8])->MemberOpenRequest{
 let mut frame=Vec::new();let mut n=bytes.len();loop{let b=(n&127)as u8;n>>=7;frame.push(b|if n==0{0}else{128});if n==0{break}}frame.extend_from_slice(bytes);frame.push(0);
 let mut pages=OwnedSchemaDecodePages::try_with_credits(OwnedSchemaDecodeCredits{maximum_pages:frame.len().div_ceil(OWNED_SCHEMA_DECODE_PAGE_BYTES),maximum_bytes:frame.len()}).unwrap();for page in frame.chunks(OWNED_SCHEMA_DECODE_PAGE_BYTES){pages.admit_page(OwnedSchemaDecodePage::try_from_slice(page).unwrap()).unwrap()}pages.seal().unwrap();
 let expected=ArtifactRef{artifact_id:"value-original".into(),dialect:ArtifactDialect{artifact_kind:"s.stdio.semio".into(),standard:"v1".into(),subset:"value".into()}};
 MemberOpenRequest::new(OperationId(91),Generation(7),1000,expected,None,pages,semio_os_spr::ActorId("author".into())).admit(1).unwrap_or_else(|_|panic!("Value request admission"))
}
fn close_value<T:RetireOwned>(caller:&mut OriginalJobFixtureCaller,value:T){let mut close=ControlledRetirement::new(value).unwrap_or_else(|_|panic!("value retirement admission"));for _ in 0..100000{if close.terminal_is_empty(){return}match caller.with_effect(grant(),|effect|close.step(grant().maximum_copy_bytes,effect)).unwrap(){RetainedWorkPoll::Complete(turn)=>{turn.result.unwrap();},RetainedWorkPoll::Pending{..}=>panic!("retirement pending")}}panic!("value retirement stalled")}
fn run(expected:SemioValueSnapshot){run_bounded(expected,None)}
fn run_bounded(expected:SemioValueSnapshot,fuel:Option<u64>){
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(91),Generation(7),RetainedCloneGrant{maximum_items:1<<40,maximum_copy_bytes:1<<34,maximum_capacity_bytes:1<<34,maximum_release_bytes:1<<34,maximum_depth:4096},||Some(1),u64::MAX,1<<40);caller.retain_dispatch().unwrap();
 let mut decoder=caller.admitted_decoder();let mut open=ValueOpen::begin(request(&expected.encode_pack())).unwrap_or_else(|_|panic!("Value open admission"));let mut failure=None;let mut ready=false;
 assert!(!open.terminal_is_empty());let demand=open.next_demand(grant().maximum_copy_bytes).unwrap();let denied=RetainedCloneGrant{maximum_items:0,..grant()};let(poll,heap)=caller.with_source_effect(denied,|effect|semio_framework_value_testing_allocator::observe_retirement_allocations(||open.close_step(grant().maximum_copy_bytes,effect))).unwrap_or_else(|_|panic!("denied source effect not admitted"));assert_eq!(heap,(0,0));match poll{RetainedWorkPoll::Complete(turn)=>assert_eq!(turn.result.unwrap().progress(),Default::default()),RetainedWorkPoll::Pending{..}=>panic!("denied retirement pending")};assert!(!open.terminal_is_empty());assert_eq!(open.next_demand(grant().maximum_copy_bytes).unwrap(),demand);
 if let Some(fuel)=fuel{caller.renew_each_turn(fuel,u64::MAX);}
 for _ in 0..100000{match caller.turn_with_decoder(grant(),&mut decoder,|cx|open.step(cx,grant())){Ok(MemberSnapshotOpenStep::Ready)=>{ready=true;break},Ok(MemberSnapshotOpenStep::Pending(_))=>{},Ok(other)=>{failure=Some(format!("unexpected open: {other:?}"));break},Err(error)=>{failure=Some(format!("{error:?}"));break}}}
 caller.renew_each_turn(1<<30,u64::MAX);
 if ready{let(result,heap)=caller.turn(grant(),|cx|Ok(semio_framework_value_testing_allocator::observe_retirement_allocations(||open.take_ready(cx).unwrap()))).unwrap();assert_eq!(heap,(0,0));let(snapshot,mut source)=result.expect("funded snapshot handoff");assert_eq!(snapshot,expected);close_value(&mut caller,snapshot);while !source.terminal_is_empty(){source.close_step(grant()).unwrap();}}
 for _ in 0..100000{if open.terminal_is_empty(){break}match caller.with_source_effect(grant(),|effect|open.close_step(grant().maximum_copy_bytes,effect)).unwrap(){RetainedWorkPoll::Complete(turn)=>{turn.result.unwrap();},RetainedWorkPoll::Pending{..}=>panic!("open retirement pending")}}
 assert!(open.terminal_is_empty());drop(open);for _ in 0..100000{if decoder.terminal_is_empty(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{decoder.close_on_source(cx)?;Ok(())})).unwrap();}assert!(decoder.terminal_is_empty());close_value(&mut caller,expected);caller.retire(grant());assert!(ready,"Value original member failed: {failure:?}");
}
#[test]
fn value_selected_member_opens_neutral_nested_bytes_and_ref_ordinal_records(){
 let corpus:serde_json::Value=serde_json::from_str(include_str!("../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🎛️semantic.json")).unwrap();
 run(SemioValueSnapshot::default());
 for row in corpus["cases"].as_array().unwrap(){
  let input=&row["sourceSnapshot"];let snapshot=SemioValueSnapshot::from_value(DslValue::from(input)).unwrap();assert_eq!(serde_json::Value::from(snapshot.to_value()),*input);run(snapshot);
 }
}
#[test]
fn value_member_opens_a_large_record_under_bounded_turns(){
 let items:Vec<serde_json::Value>=(0..2048).map(|index|serde_json::json!({"kind":"str","value":format!("photos/roll λ🙂 {index}.jpg")})).collect();
 let input=serde_json::json!({"schema":"stdio.semio.value","root":{"kind":"list","items":items},"nodes":[]});
 for fuel in [8192,65536,1048576]{let snapshot=SemioValueSnapshot::from_value(DslValue::from(&input)).unwrap();assert_eq!(serde_json::Value::from(snapshot.to_value()),input);run_bounded(snapshot,Some(fuel));}
}
