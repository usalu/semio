//! 🫴️ Genuine guest database admission preserves original backing before and after cancellation.

use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework::sqlite_snapshot::SnapshotEncoding;
use semio_framework::sqlite_snapshot::SqliteDatabase;
use semio_framework::sqlite_snapshot::SqliteRow;
use semio_framework::sqlite_snapshot::SqliteSnapshotControl;
use semio_framework::sqlite_snapshot::SqliteValue;
use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::NativeEncodeControl;
use semio_framework_value::RetainedCloneGrant;
use semio_framework_value::RetainedCloneProgress;
use semio_framework_value::ValueRefusalKind;
use semio_framework_value::{OriginalRetirementFailure,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll};
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value_testing_admission::{bank_run,driven,driven_stock,with_original_invocation,Authorities,BankWallet,EffectBank};
use semio_framework_value::native_encoding::NativeEncodeRetirementRecipient;
use std::cell::Cell;
#[cfg(not(target_arch = "wasm32"))]
use crate::guest_document_codec::{guest_sqlite_import, guest_sqlite_import_coordinate};

const CLOSE_WORK:u64=1<<40;

/// ♻️ Settles one funded turn of a close that must complete inside its own step.
fn settled<T,E>(poll:RetainedWorkPoll<T,E>)->RetainedWorkOutcome<T,E>{match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{..}=>panic!("guest close turn stayed pending")}}

/// ♻️ Closes the encoder's retirement recipient for one funded turn under a genuine original effect.
fn close_encode(native:&mut NativeEncodeControl<'_>,grant:RetainedCloneGrant)->Result<RetainedCloneStep,OriginalRetirementFailure>{
    let mut bank=EffectBank::new(BankWallet::new(driven_stock::<OriginalRetirementFailure>(grant),CLOSE_WORK));
    settled(driven::<OriginalRetirementFailure>(&mut bank,grant,CLOSE_WORK,|effect,reply,recover|if recover{native.recover_close_retirement_recipient_into(grant.maximum_copy_bytes,effect,reply)}else{native.close_retirement_recipient_into(grant.maximum_copy_bytes,effect,reply)}).0).result
}

/// ♻️ Steps one controlled owner for one funded turn under a genuine original effect and observes only the step's own backing.
fn step_owner<T:RetireOwned>(owner:&mut ControlledRetirement<T>,grant:RetainedCloneGrant)->(RetainedCloneStep,usize,usize){
    let mut bank=EffectBank::new(BankWallet::new(grant,CLOSE_WORK));let mut observed=(0,0);
    let step=settled(bank_run(&mut bank,grant,CLOSE_WORK,|effect|{let mut out=None;with_original_invocation(None,effect,&mut |effect|{let(poll,born,released)=semio_framework_trace_memory_testing::observe_backing(||owner.step(grant.maximum_copy_bytes,effect));observed=(born,released);out=Some(poll)}).ok().expect("guest owner invocation");out.expect("guest owner step ran")}).0).result.ok().expect("guest owner close step");
    (step,observed.0,observed.1)
}

/// 🧪️ Reads a committed fixture from the package directory at run time instead of embedding it in the test binary.


fn fixture()->serde_json::Value{serde_json::from_str(fixture_text!("../../../🏠️workspace/🪶️sqlite/🧪️tests/🧫️fixtures/guest-input-slot.json")).unwrap()}

fn original(f:&serde_json::Value)->Option<SqliteDatabase>{let mut database=SqliteDatabase::from_schema(f["schema"].as_str().unwrap()).unwrap();database.tables[0].rows.push(SqliteRow{rowid:1,values:vec![SqliteValue::Integer(1),SqliteValue::Text(f["value"].as_str().unwrap().into())]});Some(database)}

#[test]
fn probe_sqlite_original_guest_input_slot_refuses_before_adoption(){
 let f=fixture();let dialect=semio_framework_artifact_reference::ArtifactDialect::parse_coordinate(f["dialect"].as_str().unwrap()).unwrap();let mut database=original(&f);let pointer=database.as_ref().unwrap().tables[0].rows[0].text(1).unwrap().as_ptr();let mut observe=|_|true;let mut native=NativeEncodeControl::new(f["nativeMaximumBytes"].as_u64().unwrap()as usize,&mut observe);let mut sql_observe=|_|true;let mut sql=SqliteSnapshotControl::new(&mut sql_observe,Default::default());let mut owner=store::NativeSnapshotEncodeOwner::new(&mut native,serde_json::from_value(f["deniedCloseGrant"].clone()).unwrap());let mut output=None;let outcome=guest_sqlite_import("unregistered.original",&dialect,&mut database,SnapshotEncoding::Text,&mut output,&mut sql,&mut owner);let failure=match outcome.result{Err(error)=>error,Ok(())=>output.unwrap().unwrap_err().cause};assert_eq!(failure.kind(),ValueRefusalKind::WorkLimit);assert_eq!(owner.progress(),RetainedCloneProgress::default());assert!(database.is_some());assert_eq!(database.as_ref().unwrap().tables[0].rows[0].text(1).unwrap().as_ptr(),pointer);assert_eq!(serde_json::to_value(database.as_ref().unwrap().tables[0].rows[0].text(1).unwrap()).unwrap(),f["value"]);
}

#[test]
fn probe_sqlite_original_guest_input_slot_canceled_body_retains_receiving_owner(){
 let f=fixture();let caller:RetainedCloneGrant=serde_json::from_value(f["grant"].clone()).unwrap();let dialect=semio_framework_artifact_reference::ArtifactDialect::parse_coordinate(f["dialect"].as_str().unwrap()).unwrap();let mut database=original(&f);let live=Cell::new(true);let mut observe=|_|live.get();let mut recipient=NativeEncodeRetirementRecipient::new();let mut native=NativeEncodeControl::new(f["nativeMaximumBytes"].as_u64().unwrap()as usize,&mut observe);native.install_retirement_recipient(&mut recipient).unwrap();Authorities::new().lend_encode(&mut native,caller,|native|{let mut sql_observe=|_|{live.set(false);false};let mut sql=SqliteSnapshotControl::new(&mut sql_observe,Default::default());let mut owner=store::NativeSnapshotEncodeOwner::new(native,caller);let mut output=None;let outcome=guest_sqlite_import("unregistered.original",&dialect,&mut database,SnapshotEncoding::Text,&mut output,&mut sql,&mut owner);let failure=match outcome.result{Err(error)=>error,Ok(())=>output.unwrap().unwrap_err().cause};assert_eq!(failure.kind(),ValueRefusalKind::Canceled);assert!(owner.progress().retained_capacity_bytes>0);drop(owner);assert!(database.is_none());assert!(native.has_retirement_owner());Ok(())}).unwrap();live.set(true);let denied=match close_encode(&mut native,serde_json::from_value(f["deniedCloseGrant"].clone()).unwrap()){Ok(step)=>step.progress(),Err(failure)=>{let progress=failure.retained_progress();drop(failure);progress}};assert_eq!(denied,RetainedCloneProgress::default());assert!(native.has_retirement_owner());let close:RetainedCloneGrant=serde_json::from_value(f["closeGrant"].clone()).unwrap();assert_eq!(f["closeAuthority"],"independentCallerWallet");let mut authorities=Authorities::new();let mut receipt=RetainedCloneProgress::default();for _ in 0..f["maximumTurns"].as_u64().unwrap(){if !native.has_retirement_owner(){break}assert!(receipt.fits(close));let remaining=RetainedCloneGrant{maximum_items:close.maximum_items-receipt.copied_items,maximum_copy_bytes:close.maximum_copy_bytes-receipt.copied_bytes,maximum_capacity_bytes:close.maximum_capacity_bytes-receipt.retained_capacity_bytes,maximum_release_bytes:close.maximum_release_bytes-receipt.released_bytes,..close};let mut turn=None;authorities.lend_encode(&mut native,remaining,|native|{turn=Some(close_encode(native,remaining));Ok(())}).unwrap();let step=turn.unwrap().unwrap_or_else(|failure|panic!("guest recipient close failed: {failure:?}"));receipt=receipt.checked_add(step.progress()).unwrap();}assert!(!native.has_retirement_owner());
}

#[test]
fn probe_sqlite_original_coordinate_prebirth_keeps_exact_slot_and_physical_receipt(){
 let f:serde_json::Value=serde_json::from_str(fixture_text!("../../../🏠️workspace/🪶️sqlite/🧪️tests/🧫️fixtures/coordinate.json")).unwrap();let original:RetainedCloneGrant=serde_json::from_value(f["bodyGrant"].clone()).unwrap();let close:RetainedCloneGrant=serde_json::from_value(f["closeGrant"].clone()).unwrap();let bytes=f["originalBytes"].as_u64().unwrap()as usize;let dialect=semio_framework_artifact_reference::ArtifactDialect::parse_coordinate(f["coordinate"].as_str().unwrap()).unwrap();
 for axis in ["work","copy","capacity","depth"]{let mut denied=original;match axis{"work"=>denied.maximum_items=0,"copy"=>denied.maximum_copy_bytes=f["oneShortBytes"].as_u64().unwrap()as usize,"capacity"=>denied.maximum_capacity_bytes=f["oneShortBytes"].as_u64().unwrap()as usize,"depth"=>denied.maximum_depth=0,_=>unreachable!()};let mut coordinate=String::new();let pointer=coordinate.as_ptr();let mut accept=|_|true;let mut native=NativeEncodeControl::new(bytes,&mut accept);let mut owner=store::NativeSnapshotEncodeOwner::new(&mut native,denied);let(result,born,released)=semio_framework_trace_memory_testing::observe_backing(||guest_sqlite_import_coordinate(&dialect,&mut coordinate,&mut owner));assert_eq!(result.unwrap_err().kind,match axis{"work"=>ValueRefusalKind::WorkLimit,"depth"=>ValueRefusalKind::DepthLimit,_=>ValueRefusalKind::OwnershipLimit});assert_eq!((born,released,owner.progress()),(0,0,RetainedCloneProgress::default()));assert_eq!((coordinate.as_ptr(),coordinate.len(),coordinate.capacity()),(pointer,0,0));}
 let mut coordinate=String::new();let mut accept=|_|true;let mut native=NativeEncodeControl::new(bytes,&mut accept);let mut owner=store::NativeSnapshotEncodeOwner::new(&mut native,original);let(result,born,released)=semio_framework_trace_memory_testing::observe_backing(||guest_sqlite_import_coordinate(&dialect,&mut coordinate,&mut owner));result.unwrap();assert_eq!((born,released),(bytes,0));assert_eq!(owner.progress(),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:bytes,released_bytes:0});assert_eq!(coordinate.capacity(),bytes);assert_eq!(coordinate,f["coordinate"].as_str().unwrap());drop(owner);
 let mut destination=semio_framework_value::retirement::controlled::ControlledRetirement::new(coordinate).ok().unwrap();let pointer=destination.original().unwrap().as_ptr();let(zero,born,released)=step_owner(&mut destination,serde_json::from_value(f["deniedCloseGrant"].clone()).unwrap());assert_eq!((zero.progress(),born,released),(RetainedCloneProgress::default(),0,0));assert_eq!(destination.original().unwrap().as_ptr(),pointer);let mut receipt=RetainedCloneProgress::default();for _ in 0..4096{if destination.terminal_is_empty(){break}assert!(receipt.fits(close));let remaining=RetainedCloneGrant{maximum_items:close.maximum_items-receipt.copied_items,maximum_copy_bytes:close.maximum_copy_bytes-receipt.copied_bytes,maximum_capacity_bytes:close.maximum_capacity_bytes-receipt.retained_capacity_bytes,maximum_release_bytes:close.maximum_release_bytes-receipt.released_bytes,..close};let(step,born,released)=step_owner(&mut destination,remaining);assert_eq!((born,released),(step.progress().retained_capacity_bytes,step.progress().released_bytes));receipt=receipt.checked_add(step.progress()).unwrap();}assert!(destination.terminal_is_empty());assert_eq!(receipt.released_bytes,bytes+receipt.retained_capacity_bytes);
}

#[test]
fn probe_sqlite_original_coordinate_cancellation_retains_paid_original_prefix(){
 let f:serde_json::Value=serde_json::from_str(fixture_text!("../../../🏠️workspace/🪶️sqlite/🧪️tests/🧫️fixtures/coordinate.json")).unwrap();let original:RetainedCloneGrant=serde_json::from_value(f["bodyGrant"].clone()).unwrap();let close:RetainedCloneGrant=serde_json::from_value(f["closeGrant"].clone()).unwrap();let bytes=f["originalBytes"].as_u64().unwrap()as usize;let copied=f["canceledCopyBytes"].as_u64().unwrap()as usize;let dialect=semio_framework_artifact_reference::ArtifactDialect::parse_coordinate(f["coordinate"].as_str().unwrap()).unwrap();let mut coordinate=String::new();let mut observe=|progress:semio_framework_value::native_encoding::NativeEncodeProgress|progress.completed<copied;let mut native=NativeEncodeControl::new(bytes,&mut observe);let mut owner=store::NativeSnapshotEncodeOwner::new(&mut native,original);let(result,born,released)=semio_framework_trace_memory_testing::observe_backing(||guest_sqlite_import_coordinate(&dialect,&mut coordinate,&mut owner));let error=result.unwrap_err();assert_eq!(error.kind,ValueRefusalKind::Canceled);let progress=RetainedCloneProgress{copied_items:1,copied_bytes:copied,retained_capacity_bytes:bytes,released_bytes:0};assert_eq!(owner.progress(),progress);assert_eq!(error.retained_progress(),progress);assert_eq!((born,released),(bytes,0));assert_eq!((coordinate.as_str(),coordinate.capacity()),(f["canceledPrefix"].as_str().unwrap(),bytes));drop(owner);
 let mut destination=semio_framework_value::retirement::controlled::ControlledRetirement::new(coordinate).ok().unwrap();let mut receipt=RetainedCloneProgress::default();for _ in 0..4096{if destination.terminal_is_empty(){break}assert!(receipt.fits(close));let grant=RetainedCloneGrant{maximum_items:close.maximum_items-receipt.copied_items,maximum_copy_bytes:close.maximum_copy_bytes-receipt.copied_bytes,maximum_capacity_bytes:close.maximum_capacity_bytes-receipt.retained_capacity_bytes,maximum_release_bytes:close.maximum_release_bytes-receipt.released_bytes,..close};let(step,born,released)=step_owner(&mut destination,grant);assert_eq!((born,released),(step.progress().retained_capacity_bytes,step.progress().released_bytes));receipt=receipt.checked_add(step.progress()).unwrap();}assert!(destination.terminal_is_empty());assert_eq!(receipt.released_bytes,bytes+receipt.retained_capacity_bytes);
}
