//! 🧪️ The real Raster lane defaults, pointer handoff and cancelled prefixes use one original receiving continuation.
use super::*;
use semio_framework_job::{OriginalJobFixtureCaller,OriginalJobDecodeOwner,StepContext,OriginalTurnFailure,OperationId,Generation};
use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome,ToValue};
type Source=original_ephemeral::OriginalEphemeralSource<semio_plugin::EditorApp<RasterPlayApp>,RasterEphemeralDeclaration>;
fn grant()->RetainedCloneGrant{semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation}
fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<24,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:4096}}
fn turn<T>(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,run:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->T{caller.turn_with_decoder(grant(),decoder,run).unwrap()}
#[test]
fn real_raster_ephemeral_lanes_preserve_authored_values_and_original_roots(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../fixture.json")).unwrap();
 assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(grant(),Source::birth_demands()),"mounted preparation must fund the original ephemeral source");
 for cutoff in [0usize,1,3,5,10,16,usize::MAX]{
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(576),Generation(26),stock(),||Some(1),u64::MAX,1<<24);let mut decoder=OriginalJobDecodeOwner::empty();let mut source=None;let mut birth=semio_plugin_store_lifecycle::original_store_genesis::OriginalStoreBirth::default();
  for _ in 0..1024{if turn(&mut caller,&mut decoder,|cx|Source::admit(cx,&mut birth,&mut source)){break}}assert!(source.is_some());let mut ready=false;
  for _ in 0..cutoff.min(65536){ready=turn(&mut caller,&mut decoder,|cx|source.as_mut().unwrap().advance(cx));if ready{break}}
  let mut stores=None;
  if cutoff==usize::MAX{assert!(ready);let root=std::sync::Arc::as_ptr(source.as_ref().unwrap().stores_ref().unwrap().presence().original_local_root().unwrap());let mut handed=false;for _ in 0..65536{if turn(&mut caller,&mut decoder,|cx|source.as_mut().unwrap().take(cx,&mut stores)){handed=true;break}}assert!(handed,"ephemeral source must complete its original handoff and receipt");let actual=stores.as_ref().unwrap().presence();assert_eq!(std::sync::Arc::as_ptr(actual.original_local_root().unwrap()),root);assert_eq!(serde_json::to_value(actual.local().to_value()).unwrap(),fixture["presence"]);assert!(source.as_ref().unwrap().terminal_is_empty());}
  caller.cancel().cancel_now();for _ in 0..65536{if source.as_ref().unwrap().terminal_is_empty(){break}turn(&mut caller,&mut decoder,|cx|cx.with_original_retirement(|cx|source.as_mut().unwrap().close_step(cx)));}assert!(source.as_ref().unwrap().terminal_is_empty());
  let d=Source::boxed_release_demands();turn(&mut caller,&mut decoder,|cx|cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,d,|_|{source=None;RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})),work:1}})?;Ok(())}));
  if let Some(stores)=stores.as_mut(){for _ in 0..65536{if stores.terminal_is_empty(){break}turn(&mut caller,&mut decoder,|cx|cx.with_original_retirement(|cx|stores.close_step(cx)));}assert!(stores.terminal_is_empty());}
  for _ in 0..65536{if birth.terminal_is_empty(){break}turn(&mut caller,&mut decoder,|cx|birth.close_step(cx));}assert!(birth.terminal_is_empty());
  while !decoder.terminal_is_empty(){caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(32768)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}caller.retire(stock());
 }
}
