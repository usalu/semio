//! 🔁️ The actual public snapshot hop retains native, metadata and physical ownership together.
use pack::snapshot::ArtifactSqliteSnapshot as _;
use semio_framework_artifact_reference::{ArtifactDialect,Dialect,StandardId,SubsetId};
use semio_os_kernel::{self as store,io_schema::*,io::{register_native_snapshot_codec,io_mechanism::{io_route,io_run_with_snapshot_control,IoRunControl}},sqlite_snapshot::*};
use semio_framework_value::{NativeEncodeControl, ValueError, ValueRefusalKind, native_encoding::NativeEncodeProgress};
use semio_framework_value_native_owned::{native_decoding::NativeDecodeControl, native_decoding::NativeDecodeProgress};
use semio_framework_io_control::{NativeSnapshotFailure,native_snapshot_turn};use semio_framework_value::RetainedWorkOutcome;use crate::receiving::*;
use std::{io::Write,process::{Command,Stdio}};
static ENCODE_STAGE_GROWTH:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
const DOMAIN:&str="CREATE TABLE transfer_literal (id INTEGER PRIMARY KEY, literal TEXT NOT NULL);";
fn neutral()->serde_json::Value{crate::fixture_json(file!(), "../../../../../../🔨️modules/🚪️io/🪶️sqlite-snapshot/🧪️tests/🧫️fixtures/🔁️transfer/🔣️.json")}
fn snapshot_grant()->semio_framework_value::RetainedCloneGrant{serde_json::from_value(neutral()["snapshotGrant"].clone()).unwrap()}
fn dialect()->Dialect{Dialect{artifact_kind:"fixture.sqlite-transfer",standard:StandardId("1"),subset:SubsetId("*")}}
fn reserve<T>(count:usize,control:&mut SqliteSnapshotControl<'_>)->Result<Vec<T>,ValueError>{control.admit_allocation_bytes(count.checked_mul(std::mem::size_of::<T>()).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"transfer fixture backing overflow"))?)?;let mut v=Vec::new();v.try_reserve_exact(count).map_err(|_|ValueError::new(ValueRefusalKind::AllocationFailed,"transfer fixture allocation failed"))?;Ok(v)}
fn copy_decode(text:&str,phase:SqliteSnapshotPhase,control:&mut SqliteSnapshotControl<'_>)->Result<String,ValueError>{control.allocation_stage(phase,|remaining,progress,allocation|{let mut callback=|p:NativeDecodeProgress|progress(p.completed,p.total);let mut child=allocation.decode(remaining,&mut callback);let value=child.copy_text(text);(value,child.owned_bytes())})?}
#[derive(Clone,PartialEq,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_value::RetireOwned)]
struct TransferSnapshot(String);
#[derive(Clone,Default,PartialEq,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_value::RetireOwned)]
struct TransferDiff { literal:Option<String> }
#[derive(Clone,PartialEq,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_value::RetireOwned)]
struct TransferMutation { literal:String }
impl semio_framework_pack_json::ArtifactCanonicalJsonTree for TransferMutation {
 fn canonical_tree_node(&self)->Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>,ValueError>{self.literal.canonical_tree_node()}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree,ValueError>{self.literal.canonical_tree_child(ordinal)}
 fn canonical_tree_key(&self,ordinal:usize)->Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>,ValueError>{self.literal.canonical_tree_key(ordinal)}
}
impl store::DiffAlgebra<TransferSnapshot> for TransferDiff {

 fn is_empty(&self)->bool{self.literal.is_none()}
}

impl store::ColdDiffAlgebra<TransferSnapshot> for TransferDiff {
 fn inverse(&self,base:&TransferSnapshot)->Self{Self{literal:self.literal.as_ref().map(|_|base.0.clone())}}
}
impl store::MutationDiff<TransferSnapshot> for TransferDiff {


}

impl store::ColdMutationDiff<TransferSnapshot> for TransferDiff {
 fn absorb(&mut self,other:Self){if other.literal.is_some(){self.literal=other.literal;}}

 fn apply(&self,base:&mut TransferSnapshot,_:store::ApplyCapability)->store::MutationApplyResult<()> {
        if let Some(value) = &self.literal { base.0 = value.clone(); }
        Ok(())
    }
}
impl store::Mutation<TransferSnapshot> for TransferMutation {
 type Diff=TransferDiff;
 const DESCRIPTORS:&'static[store::MutationLeafDescriptor]=&[store::MutationLeafDescriptor{schema_version:1,owner:"fixture.sqlite-transfer",semantic_kind:"replace-literal",display_name:"Replace Literal",emoji:"🔁️",aggregate_variant:"TransferMutation",payload_schema:"fixture.sqlite-transfer/replace",text_opcode:None,binary_tag:None,invertibility:store::MutationInvertibility::ExplicitMutation,diff_participation:store::MutationDiffParticipation::Detect,outcome_classes:&[store::MutationOutcomeClass::Applied],composition:store::MutationComposition::Atomic,required_language_surfaces:&[store::MutationLanguageSurface::Rust,store::MutationLanguageSurface::JsonSchema]}];
 fn descriptor(&self)->&'static store::MutationLeafDescriptor{&Self::DESCRIPTORS[0]}


}

impl store::ColdMutation<TransferSnapshot> for TransferMutation {
    type ReferenceDiff = TransferDiff;
 fn diff(&self,base:&TransferSnapshot)->store::MutationOutcome<TransferDiff>{if self.literal==base.0{store::MutationOutcome::empty()}else{store::MutationOutcome::new(TransferDiff{literal:Some(self.literal.clone())})}}
 fn inverse(&self,base:&TransferSnapshot)->Result<Vec<Self>,ValueError>{Ok(vec![Self{literal:base.0.clone()}])}
}
impl store::OpText for TransferMutation {
 fn parse_op(text:&str)->Result<Self,store::TextError>{Ok(Self{literal:text.to_owned()})}
 fn print_op(&self)->String{self.literal.clone()}
}
store::original_pack_value_operation_receiving!(TransferMutation);
impl store::OpBinary for TransferMutation {
 fn encode_op(&self)->Result<Vec<u8>,store::ProtocolError>{Ok(self.literal.as_bytes().to_vec())}
 fn decode_op(bytes:&[u8])->Result<Self,store::ProtocolError>{std::str::from_utf8(bytes).map(|text|Self{literal:text.to_owned()}).map_err(|error|store::ProtocolError::from(store::PackError::from(ValueError::new(ValueRefusalKind::InvalidValue,error.to_string()))))}
}
impl pack::snapshot::ArtifactDsl for TransferSnapshot {
 const EXTENSION:&'static str="transfer";
 fn parse_dsl(text:&str)->Result<Self,store::TextError>{Ok(Self(text.to_owned()))}
 fn print_dsl(&self)->String{self.0.clone()}
}
impl pack::snapshot::ArtifactPack for TransferSnapshot {
 fn encode_pack_with(&self,_:&store::PackEncodeOptions)->Result<Vec<u8>,store::PackError>{Ok(self.0.as_bytes().to_vec())}
 fn decode_pack_with(bytes:&[u8],_:&store::PackDecodeOptions)->Result<Self,store::PackError>{std::str::from_utf8(bytes).map(|text|Self(text.to_owned())).map_err(|error|store::PackError::from(ValueError::new(ValueRefusalKind::InvalidValue,error.to_string())))}
 fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> { Self::decode_pack_from_source_owned(source, options) }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for TransferSnapshot {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}
impl store::os_store::serialization::ArtifactSqliteSnapshotHost for TransferSnapshot {
 
 fn decode_sqlite_snapshot_native(payload:&IoPayload,control:&mut SqliteSnapshotControl<'_>,native_owner:&mut store::NativeSnapshotDecodeOwner<'_, '_>,output:&mut Option<Output<Self>>)->Outcome{
  staged_turn(native_owner.receive::<Self,Output<Self>,NativeSnapshotFailure>(output,&mut |slot,out,_marker,_unwind,native,body|{let turn=native_snapshot_turn(|work|{work.performed();
   control.checkpoint(SqliteSnapshotPhase::DecodeNative,0,1)?;control.check_rows(1)?;let before=native.owned_bytes();let bytes=match payload{IoPayload::Text(text)=>text.len(),IoPayload::Binary(bytes)=>bytes.len()};control.check_value_bytes(bytes)?;if bytes>native.maximum_bytes().saturating_sub(before){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"transfer snapshot exceeds original native decode capacity").into())}
   *slot=Some(Self(String::new()));let text=match payload{IoPayload::Text(text)=>text.as_str(),IoPayload::Binary(bytes)=>native.borrow_text(bytes)?};body.copy_text_receiving(native,text,&mut slot.as_mut().unwrap().0,1)?;control.admit_native_allocation_bytes(native.owned_bytes()-before)?;Ok(slot.take().unwrap())
  });RetainedWorkOutcome{result:turn.result.map(|value|{*out=Some(Ok(value))}),work:turn.work}}))
 }

 fn preflight_sqlite_snapshot_encoding(&self,_:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>)->Result<(),ValueError>{control.check_value_bytes(self.0.len())}
 fn encode_sqlite_snapshot_native(&self,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,native_owner:&mut store::NativeSnapshotEncodeOwner<'_, '_>,output:&mut Option<Output<IoPayload>>)->Outcome{
  staged_turn(native_owner.receive::<IoPayload,Output<IoPayload>,NativeSnapshotFailure>(output,&mut |slot,out,_marker,_unwind,native,body|{let turn=native_snapshot_turn(|work|{work.performed();
   self.preflight_sqlite_snapshot_encoding(encoding,control)?;let before=native.owned_bytes();if self.0.len()>native.maximum_bytes().saturating_sub(before){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"transfer snapshot exceeds original native encode capacity").into())}
   *slot=Some(match encoding{SnapshotEncoding::Text=>IoPayload::Text(String::new()),SnapshotEncoding::Binary=>IoPayload::Binary(Vec::new())});
   match slot.as_mut().unwrap(){IoPayload::Text(text)=>body.copy_encode_text_into(native,&self.0,text,1)?,IoPayload::Binary(bytes)=>{body.allocate_encode_vec_into(native,self.0.len(),bytes,1)?;body.admit_frontier(semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:self.0.len(),maximum_depth:1,..Default::default()})?;bytes.extend_from_slice(self.0.as_bytes());body.record_progress(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:self.0.len(),..Default::default()})?}}
   let growth=native.owned_bytes()-before;ENCODE_STAGE_GROWTH.store(growth,std::sync::atomic::Ordering::SeqCst);control.admit_native_allocation_bytes(growth)?;Ok(slot.take().unwrap())
  });RetainedWorkOutcome{result:turn.result.map(|value|{*out=Some(Ok(value))}),work:turn.work}}))
 }
}
impl pack::snapshot::ArtifactSqliteSnapshot for TransferSnapshot {
const SQLITE_SCHEMA:&'static str=DOMAIN;
fn to_sqlite_database(&self,control:&mut SqliteSnapshotControl<'_>)->Result<SqliteDatabase,ValueError>{
  control.check_rows(1)?;control.check_value_bytes(self.0.len())?;control.checkpoint(SqliteSnapshotPhase::ProjectSnapshot,0,1)?;let literal=copy_decode(&self.0,SqliteSnapshotPhase::ProjectSnapshot,control)?;
  let mut values=reserve(2,control)?;values.push(SqliteValue::Integer(1));values.push(SqliteValue::Text(literal));let mut rows=reserve(1,control)?;rows.push(SqliteRow{rowid:1,values});let name=copy_decode("transfer_literal",SqliteSnapshotPhase::ProjectSnapshot,control)?;let sql=copy_decode(DOMAIN,SqliteSnapshotPhase::ProjectSnapshot,control)?;let mut tables=reserve(1,control)?;tables.push(SqliteTable{name,sql,rows});control.checkpoint(SqliteSnapshotPhase::ProjectSnapshot,1,1)?;Ok(SqliteDatabase{tables})
 }
fn from_sqlite_database(database:&SqliteDatabase,control:&mut SqliteSnapshotControl<'_>)->Result<Self,ValueError>{let literal=database.table("transfer_literal")?.single_row()?.text(1)?;control.check_value_bytes(literal.len())?;copy_decode(literal,SqliteSnapshotPhase::ReconstructSnapshot,control).map(Self)}
}
fn publish(){let codec=store::artifact_codec::<TransferSnapshot,TransferMutation>("fixture.sqlite-transfer/v1");register_native_snapshot_codec(dialect(),codec).unwrap();}
fn close_original(native:&mut IoRunControl<'_, '_>)->Result<(),ValueError>{
 {let mut owner=native.snapshot_decode()?;while owner.native().has_retirement_owner(){let grant=owner.remaining_grant();let turn=crate::original_close::close_decode(owner.native(),grant);let step=turn.result.expect("original decode retirement close");let progress=step.progress();owner.record_progress(progress)?;if progress==Default::default(){return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original decode retirement made no progress under the remaining grant"))}}}
 {let mut owner=native.snapshot_encode()?;while owner.native().has_retirement_owner(){let grant=owner.remaining_grant();let turn=crate::original_close::close_encode(owner.native(),grant);let step=turn.result.expect("original encode retirement close");let progress=step.progress();owner.record_progress(progress)?;if progress==Default::default(){return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original encode retirement made no progress under the remaining grant"))}}}Ok(())
}
async fn run(route:&IoRoute,payload:IoPayload,limit:SqliteDatabaseLimits,progress:&mut dyn FnMut(SqliteSnapshotProgress)->bool,native:&mut IoRunControl<'_, '_>)->IoResult<IoPayload>{let mut snapshot=SqliteSnapshotControl::new(progress,limit);let result=io_run_with_snapshot_control(route,&mut Some(payload),native,&mut snapshot).await;close_original(native).unwrap();result}
fn export(payload:&IoPayload,control:&mut SqliteSnapshotControl<'_>,native:&mut store::NativeSnapshotDecodeOwner<'_, '_>)->IoResult<SqliteDatabase>{let provider=<TransferSnapshot as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec();exported(&provider,"fixture.sqlite-transfer/v1",&ArtifactDialect::from(dialect()),payload,control,native)}
fn import(database:&mut Option<SqliteDatabase>,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,native:&mut store::NativeSnapshotEncodeOwner<'_, '_>)->IoResult<IoPayload>{let provider=<TransferSnapshot as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec();imported(&provider,"fixture.sqlite-transfer/v1",&ArtifactDialect::from(dialect()),database,encoding,control,native)}
fn input(encoding:SnapshotEncoding)->IoPayload{let literal=neutral()["literal"].as_str().unwrap().to_string();match encoding{SnapshotEncoding::Binary=>IoPayload::Binary(literal.into_bytes()),SnapshotEncoding::Text=>IoPayload::Text(literal)}}
fn limits()->SqliteDatabaseLimits{SqliteDatabaseLimits{max_allocation_bytes:usize::try_from(neutral()["maximumAllocationBytes"].as_u64().unwrap()).unwrap(),..Default::default()}}
fn independent(bytes:&[u8]){let script="import{Database}from'bun:sqlite';const d=Database.deserialize(new Uint8Array(await Bun.stdin.arrayBuffer()));if(d.query('PRAGMA integrity_check').get().integrity_check!=='ok')throw Error('integrity');const r=d.query('SELECT literal FROM transfer_literal WHERE id=1').get();console.log(JSON.stringify(r));d.close();";let mut child=Command::new("bun").args(["-e",script]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();child.stdin.take().unwrap().write_all(bytes).unwrap();let output=child.wait_with_output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));assert_eq!(serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()["literal"],neutral()["literal"]);}
async fn sqlite_snapshot_transfer_allocation_export_retains_native_before_metadata_and_physical_output_law(margin:usize){
 publish();let from=ArtifactDialect::from(dialect());let sqlite=ArtifactDialect::from(SQLITE_SNAPSHOT);let route=io_route(&from,&sqlite,1).await.unwrap().value;
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{
  let grant=snapshot_grant();let mut receive=|_:NativeDecodeProgress|true;let mut emit=|_:NativeEncodeProgress|true;let mut receive_recipient=semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient::new();let mut emit_recipient=semio_framework_value::native_encoding::NativeEncodeRetirementRecipient::new();let mut receive_control=NativeDecodeControl::new(limits().max_allocation_bytes+margin,&mut receive);let mut emit_control=NativeEncodeControl::new(limits().max_allocation_bytes+margin,&mut emit);receive_control.install_retirement_recipient(&mut receive_recipient).unwrap();emit_control.install_retirement_recipient(&mut emit_recipient).unwrap();semio_framework_value_testing_admission::lend_pair(&mut receive_control,&mut emit_control,grant,|receive_control,emit_control|{semio_framework_value_testing_admission::drive(async{let mut native=IoRunControl::new(receive_control,emit_control,grant);
  let payload=input(encoding);let mut yes=|_|true;let mut direct=SqliteSnapshotControl::new(&mut yes,limits());let domain=export(&payload,&mut direct,&mut native.snapshot_decode().unwrap()).unwrap().value;close_original(&mut native).unwrap();let used=limits().max_allocation_bytes-direct.allocation_remaining_bytes();assert_eq!(domain.table("transfer_literal").unwrap().single_row().unwrap().text(1).unwrap(),neutral()["literal"].as_str().unwrap());
  let mut stages=Vec::new();let file=run(&route,payload.clone(),limits(),&mut|progress|{stages.push(progress.phase);true},&mut native).await.unwrap().value;let IoPayload::Binary(bytes)=file else{panic!("SQLite endpoint must return binary")};independent(&bytes);assert!(bytes.len()>used);
  for phase in [SqliteSnapshotPhase::DecodeNative,SqliteSnapshotPhase::ProjectSnapshot,SqliteSnapshotPhase::WritePages]{assert!(stages.contains(&phase));assert!(run(&route,payload.clone(),limits(),&mut|progress|progress.phase!=phase,&mut native).await.is_err());}
  assert!(run(&route,payload,SqliteDatabaseLimits{max_allocation_bytes:used,..limits()},&mut|_|true,&mut native).await.is_err(),"typed native and relational backing exhaust the allowance before metadata and SQLite pages may allocate");
  });Ok(())}).unwrap();
 }
 let payload=input(SnapshotEncoding::Text);let mut yes=|_|true;let grant=snapshot_grant();let mut recipient=semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient::new();let mut native=NativeDecodeControl::new(0,&mut yes);native.install_retirement_recipient(&mut recipient).unwrap();let mut checkpoint=|_|true;let mut snapshot=SqliteSnapshotControl::new(&mut checkpoint,limits());let(before,after)=(native.owned_bytes(),snapshot.allocation_remaining_bytes());let(result,heap)=semio_framework_value_testing_admission::Authorities::new().lend(&mut native,grant,|native|Ok(semio_framework_trace::observe_heap_allocations_on_this_thread(||receive_via(|output|<TransferSnapshot as store::os_store::serialization::ArtifactSqliteSnapshotHost>::decode_sqlite_snapshot_native(&payload,&mut snapshot,&mut store::NativeSnapshotDecodeOwner::new(native,grant),output))))).unwrap();assert!(result.is_err());assert_eq!((native.owned_bytes(),snapshot.allocation_remaining_bytes()),(before,after));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
}
#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_transfer_allocation_export_retains_native_before_metadata_and_physical_output(){sqlite_snapshot_transfer_allocation_export_retains_native_before_metadata_and_physical_output_law(retirement_margin()).await}
async fn sqlite_snapshot_transfer_allocation_import_retains_physical_before_reconstruction_and_native_output_law(margin:usize){
 publish();let into=ArtifactDialect::from(dialect());let sqlite=ArtifactDialect::from(SQLITE_SNAPSHOT);let export_route=io_route(&into,&sqlite,1).await.unwrap().value;let import_route=io_route(&sqlite,&into,1).await.unwrap().value;
 for encoding in [SnapshotEncoding::Binary,SnapshotEncoding::Text]{
  let grant=snapshot_grant();let mut receive=|_:NativeDecodeProgress|true;let mut emit=|_:NativeEncodeProgress|true;let mut receive_recipient=semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient::new();let mut emit_recipient=semio_framework_value::native_encoding::NativeEncodeRetirementRecipient::new();let mut receive_control=NativeDecodeControl::new(limits().max_allocation_bytes+margin,&mut receive);let mut emit_control=NativeEncodeControl::new(limits().max_allocation_bytes+margin,&mut emit);receive_control.install_retirement_recipient(&mut receive_recipient).unwrap();emit_control.install_retirement_recipient(&mut emit_recipient).unwrap();semio_framework_value_testing_admission::lend_pair(&mut receive_control,&mut emit_control,grant,|receive_control,emit_control|{semio_framework_value_testing_admission::drive(async{let mut native=IoRunControl::new(receive_control,emit_control,grant);
  let payload=input(encoding);let file=run(&export_route,payload.clone(),limits(),&mut|_|true,&mut native).await.unwrap().value;let mut yes=|_|true;let mut direct=SqliteSnapshotControl::new(&mut yes,limits());let mut domain=Some(export(&payload,&mut SqliteSnapshotControl::new(&mut|_|true,limits()),&mut native.snapshot_decode().unwrap()).unwrap().value);close_original(&mut native).unwrap();assert_eq!(import(&mut domain,encoding,&mut direct,&mut native.snapshot_encode().unwrap()).unwrap().value,payload);close_original(&mut native).unwrap();let used=limits().max_allocation_bytes-direct.allocation_remaining_bytes();let literal=neutral()["literal"].as_str().unwrap().len();let copies=usize::try_from(neutral()["importCopies"].as_u64().unwrap()).unwrap();let staged=ENCODE_STAGE_GROWTH.load(std::sync::atomic::Ordering::SeqCst);assert!(staged>=literal,"the original encoder must own the native output literal");assert_eq!(used,literal*(copies-1)+staged,"the ledger charges the reconstruction copies directly plus exactly the original encoder growth of the native stage (output literal, receiving frame, retirement capacity)");
  let mut stages=Vec::new();assert_eq!(run(&import_route,file.clone(),limits(),&mut|progress|{stages.push(progress.phase);true},&mut native).await.unwrap().value,payload);
  for phase in [SqliteSnapshotPhase::ReadPages,SqliteSnapshotPhase::ReconstructSnapshot,SqliteSnapshotPhase::EncodeNative]{assert!(stages.contains(&phase));assert!(run(&import_route,file.clone(),limits(),&mut|progress|progress.phase!=phase,&mut native).await.is_err());}
  assert!(run(&import_route,file,SqliteDatabaseLimits{max_allocation_bytes:used,..limits()},&mut|_|true,&mut native).await.is_err(),"physical relational ownership must leave less allowance for reconstruction and native output");
  });Ok(())}).unwrap();
 }
 let snapshot=TransferSnapshot(neutral()["literal"].as_str().unwrap().to_owned());let mut checkpoint=|_|true;let mut control=SqliteSnapshotControl::new(&mut checkpoint,limits());let mut yes=|_|true;let grant=snapshot_grant();let mut recipient=semio_framework_value::native_encoding::NativeEncodeRetirementRecipient::new();let mut native=NativeEncodeControl::new(0,&mut yes);native.install_retirement_recipient(&mut recipient).unwrap();let before=control.allocation_remaining_bytes();let(result,heap)=semio_framework_value_testing_admission::Authorities::new().lend_encode(&mut native,grant,|native|Ok(semio_framework_trace::observe_heap_allocations_on_this_thread(||receive_via(|output|<TransferSnapshot as store::os_store::serialization::ArtifactSqliteSnapshotHost>::encode_sqlite_snapshot_native(&snapshot,SnapshotEncoding::Binary,&mut control,&mut store::NativeSnapshotEncodeOwner::new(native,grant),output))))).unwrap();assert!(result.is_err());assert_eq!(native.owned_bytes(),0);assert_eq!(control.allocation_remaining_bytes(),before);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
}
#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_transfer_allocation_import_retains_physical_before_reconstruction_and_native_output(){sqlite_snapshot_transfer_allocation_import_retains_physical_before_reconstruction_and_native_output_law(retirement_margin()).await}

#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_whole_hop_original_route_refusals_preserve_caller_and_zero_authority(){
 let fixture:serde_json::Value=crate::fixture_json(file!(), "🛂️route/🧫️fixtures/🔣️.json");let grant:semio_framework_value::RetainedCloneGrant=serde_json::from_value(fixture["original"]["grant"].clone()).unwrap();let mut observations=Vec::new();
 for case in fixture["cases"].as_array().unwrap(){
  let coordinate=|value:&serde_json::Value|ArtifactDialect{artifact_kind:value["artifactKind"].as_str().unwrap().into(),standard:value["standard"].as_str().unwrap().into(),subset:value["subset"].as_str().unwrap().into()};let fidelity=match case["route"]["fidelity"].as_str().unwrap(){"Exact"=>IoFidelity::Exact,"Canonical"=>IoFidelity::Canonical,_=>unreachable!()};
  let route=IoRoute{hops:case["route"]["hops"].as_array().unwrap().iter().map(|hop|IoEntryDescriptor{from:coordinate(&hop["from"]),into:coordinate(&hop["into"]),fidelity:IoFidelity::Exact,sniffs:false}).collect(),fidelity};
  let mut input=Some(IoPayload::Text(fixture["original"]["inputText"].as_str().unwrap().into()));let pointer=match input.as_ref().unwrap(){IoPayload::Text(text)=>text.as_ptr(),_=>unreachable!()};let mut decode_observer=|_|true;let mut encode_observer=|_|true;let mut sql_observer=|_|true;let maximum=fixture["original"]["nativeMaximumBytes"].as_u64().unwrap()as usize;let mut decode=NativeDecodeControl::new(maximum,&mut decode_observer);let mut encode=NativeEncodeControl::new(maximum,&mut encode_observer);let mut original=IoRunControl::new(&mut decode,&mut encode,grant);let mut sql=SqliteSnapshotControl::new(&mut sql_observer,SqliteDatabaseLimits{max_allocation_bytes:0,..Default::default()});let sql_before=sql.allocation_remaining_bytes();
  let(ready,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||io_run_with_snapshot_control(&route,&mut input,&mut original,&mut sql));let result=ready.await;let error=result.unwrap_err();assert_eq!(error.cause.kind(),ValueRefusalKind::InvalidValue);assert_eq!(error.cause.message(),case["cause"].as_str().unwrap());assert!(error.diagnostics.is_empty());
  let literal=matches!(error.cause.cause(),Some(semio_framework_io_control::NativeSnapshotCause::Value(value))if matches!(value.message,std::borrow::Cow::Borrowed(_)));observations.push((case,heap.requested_bytes,heap.released_bytes,literal));assert_eq!(original.progress(),Default::default());assert_eq!(error.cause.retained_progress(),Default::default());assert_eq!(sql.allocation_remaining_bytes(),sql_before);let IoPayload::Text(text)=input.as_ref().unwrap()else{unreachable!()};assert_eq!(text.as_ptr(),pointer);assert_eq!(text,fixture["original"]["inputText"].as_str().unwrap());drop(original);assert_eq!((decode.owned_bytes(),encode.owned_bytes()),(0,0));assert!(!decode.has_retirement_owner()&&!encode.has_retirement_owner());
 }
 for(case,born,released,literal)in observations{assert_eq!(born,case["allocatedBytes"].as_u64().unwrap()as usize,"{}",case["id"]);assert_eq!(released,case["releasedBytes"].as_u64().unwrap()as usize,"{}",case["id"]);assert!(literal,"{}",case["id"]);}
}

/// 🛟️ The smallest retirement ceiling margin both transfer laws admit, found once by bisection so no fixture carries a hand-written number.
fn measured_need()->usize{
 static NEED:std::sync::OnceLock<usize>=std::sync::OnceLock::new();
 *NEED.get_or_init(||{
  let(mut refused,mut admitted)=(0usize,1usize<<26);
  assert!(laws_hold_with_margin(admitted),"a generous margin must admit both transfer laws");
  while admitted-refused>1{let middle=refused+(admitted-refused)/2;if laws_hold_with_margin(middle){admitted=middle}else{refused=middle}}
  admitted
 })
}

/// 🛟️ The retirement ceiling margin the native controls get above the relational allowance: the measured need plus the fixture's percentage.
fn retirement_margin()->usize{let need=measured_need();need+need*usize::try_from(neutral()["retirementMarginPercent"].as_u64().unwrap()).unwrap()/100}

/// 📏️ Whether both transfer laws hold when the native controls' ceiling exceeds the relational allowance by exactly `margin` bytes.
fn laws_hold_with_margin(margin:usize)->bool{
 std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
  semio_framework_value_testing_admission::drive(sqlite_snapshot_transfer_allocation_export_retains_native_before_metadata_and_physical_output_law(margin));
  semio_framework_value_testing_admission::drive(sqlite_snapshot_transfer_allocation_import_retains_physical_before_reconstruction_and_native_output_law(margin));
 })).is_ok()
}

#[test]
fn sqlite_snapshot_transfer_retirement_margin_covers_the_measured_need_with_the_documented_percent(){
 let need=measured_need();let margin=retirement_margin();
 assert!(need>0&&!laws_hold_with_margin(need-1),"the measured need {need} must be the smallest admitted margin");
 assert!(laws_hold_with_margin(need)&&laws_hold_with_margin(margin),"the need and the derived margin {margin} must admit both laws");
 assert!(margin>need,"the derived margin must exceed the measured need");
}
