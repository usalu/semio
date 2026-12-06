//! 🎟️ Original typed child schema and source retain exact native preparation receipts.
use semio_os_kernel::{ArtifactOwnedValueRetirementFactory, ErasedSnapshotRetirement};
use semio_plugin_decl_emission::child_emit_preparation::{ChildEmitPreparation, ChildEmitPreparationStep};
use semio_framework_diagnostic::FaultFrom;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_plugin_decl_emission::Emit;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_count::SetCount;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::TestMutation;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::TestSnapshot;
/// 🪙️ Stock of the fixture caller whose turns host the effect-shaped preparation and close below.
const EFFECT_STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:656};
const EFFECT_TURN:RetainedCloneGrant=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:656};
fn effect_caller()->semio_framework_job::OriginalJobFixtureCaller{semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(41),semio_framework_job::Generation(1),EFFECT_STOCK,||Some(1),u64::MAX,1_000_000_000)}
/// 🪙️ Runs one effect-shaped operation under `grant` inside the original performed-work effect of one paid fixture turn.
fn in_effect<R>(caller:&mut semio_framework_job::OriginalJobFixtureCaller,grant:RetainedCloneGrant,run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->R)->R{caller.turn(EFFECT_TURN,|cx|Ok(cx.with_original_effect(grant,|_,effect|run(effect))?.map(|(result,_)|result))).expect("original fixture effect turn").expect("original effect work quote admitted")}
macro_rules! observed_in{($caller:expr,$grant:expr,|$effect:ident|$body:expr)=>{in_effect($caller,$grant,|$effect|semio_framework_trace::observe_heap_allocations_on_this_thread(||$body))}}
#[test]
fn original_child_preparation_preserves_native_receipts_and_cancellation(){
 let mut caller=effect_caller();
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:65536,maximum_release_bytes:262144,maximum_depth:64};
 for count in[0,1,17]{for cut in[0,1,3,usize::MAX]{let((mut source,pointer),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let operations:Vec<TestMutation>=(0..count).map(|value|SetCount{value}.into()).collect();let pointer=operations.as_ptr();{let mut emit:Emit<TestMutation>=Emit::default();emit.child_preparations.push_back(ChildEmitPreparation::of_owned::<TestSnapshot,TestMutation>("slot","child",operations));(emit,pointer)}});let mut born=heap.requested_bytes;let mut released=heap.released_bytes;let mut turns=0;let mut ready=false;
  while turns<cut&&!ready{let demand=source.child_preparation_demands(grant.maximum_copy_bytes).unwrap();let mut denied=vec![RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_depth:0,..grant}];if demand.copy_bytes>0{denied.push(RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant});}if demand.capacity_bytes>0{denied.push(RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes-1,..grant});}if demand.release_bytes>0{denied.push(RetainedCloneGrant{maximum_release_bytes:demand.release_bytes-1,..grant});}
   for denied in denied{let(step,heap)=observed_in!(&mut caller,denied,|effect|source.prepare_child_one(effect).unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));if let Some(preparation)=source.child_preparations.front(){if let Some((original,_,_))=preparation.source_window_identity::<TestMutation>(){assert_eq!(original,pointer as usize);}}if let Some(original)=source.owned_child_emits.last().and_then(|child|child.mutations::<TestMutation>()){assert_eq!(original.as_ptr(),pointer);}}
   let(step,heap)=observed_in!(&mut caller,grant,|effect|source.prepare_child_one(effect).unwrap());let progress=step.progress();assert!(progress.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;ready=matches!(step,ChildEmitPreparationStep::Ready(_));turns+=1;assert!(turns<100000);
  }
  loop{let(step,heap)=observed_in!(&mut caller,grant,|effect|source.close_child_original(effect).unwrap());let Some(step)=step else{assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));break;};let progress=step.progress().unwrap_or_default();assert!(progress.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;turns+=1;assert!(turns<100000);}
  let((),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(source));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(born,released);
 }}
 caller.retire(EFFECT_STOCK);
}
