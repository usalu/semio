extern crate self as semio_framework_job;
extern crate self as semio_renderer_wgpu_contracts;
extern crate self as semio_ui_retained_tree;
pub use semio_framework_job_context::{RetainedCloneGrant,RetainedCloneProgress,OriginalRetainedReceipt,StepContext};
use semio_framework_job_context::{OperationId,Generation,RetainedCloneStep,receive_original_retained_work};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{RetainedWorkOutcome,ValueError};
pub mod tree { pub enum NodeKey { Explicit(String), Positional(u32,u32) } }
pub struct ScenePointerTarget {pub host_id:String,pub window_id:String,pub surface_id:String,pub key:tree::NodeKey}
pub struct ScenePointerOwner {pub target:ScenePointerTarget}
#[path="CURSOR_PATH"] mod scene_pointer_retirement;
#[path="FLIGHT_PATH"] mod flight;
use scene_pointer_retirement::ScenePointerOwnerRetirement;
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
fn fixture()->OriginalJobFixtureCaller{let mut job=OriginalJobFixtureCaller::admit(OperationId(4181),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);job.retain_dispatch().unwrap();job.renew_each_turn(1024,1<<22);job}
fn owner(key:tree::NodeKey)->ScenePointerOwner{ScenePointerOwner{target:ScenePointerTarget{host_id:String::with_capacity(257),window_id:String::with_capacity(43),surface_id:String::with_capacity(91),key}}}
#[test] fn paid_retirement_matches_actual_release_and_preserves_denial(){
 let mut job=fixture();let mut key=String::with_capacity(1301);key.push_str("🧬");let mut item=ScenePointerOwnerRetirement::new(owner(tree::NodeKey::Explicit(key)));let mut total=0;let mut observed=0;
 let denied=RetainedCloneGrant{maximum_release_bytes:0,..STOCK};job.turn(denied,|cx|cx.with_original_retirement(|cx|{let(value,work)=cx.with_original_source_effect(denied,|_,effect|item.close_step(effect))?.unwrap();let(done,p)=value?;assert!(!done);assert_eq!(p,RetainedCloneProgress::default());assert_eq!(work,0);Ok(())})).unwrap();
 while !item.is_empty(){let quote=item.next_demand();job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(value,work)=cx.with_original_source_effect(STOCK,|_,effect|{let (out,(_allocated,released))=semio_framework_value_testing_allocator::observe_retirement_allocations(||item.close_step(effect)); observed=released;out})?.unwrap();let(done,p)=value?;assert_eq!(p.released_bytes,quote.maximum_release_bytes);assert_eq!(p.released_bytes,observed);total+=p.released_bytes;receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(if done{RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)}),work})?;Ok(())})).unwrap();}assert_eq!(total,257+43+91+1301);drop(item);job.retire_exact();
}
#[test] fn positional_key_and_empty_capacity_finish(){let mut job=fixture();let mut item=ScenePointerOwnerRetirement::new(owner(tree::NodeKey::Positional(2,7)));let mut count=0;while !item.is_empty(){count+=1;job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{let(value,work)=cx.with_original_source_effect(STOCK,|_,effect|item.close_step(effect))?.unwrap();let(done,p)=value?;receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(if done{RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)}),work})?;Ok(())})).unwrap();}assert_eq!(count,5);drop(item);job.retire_exact();}

fn receipt_fixture()->OriginalJobFixtureCaller{let mut job=fixture();job.birth_returns(STOCK);job}
#[test] fn source_bound_flight_settles_and_retires_each_unit(){let mut job=receipt_fixture();let mut item=flight::ScenePointerRetirementFlight::from_source_owned(ScenePointerOwnerRetirement::new(owner(tree::NodeKey::Explicit(String::from("κλειδί")))));let mut turns=0;while item.is_pending(){turns+=1;assert!(turns<32);job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{item.step_original(cx)?;Ok(())})).unwrap();}assert!(turns>=5);drop(item);job.retire(STOCK);}
#[test] fn flight_denied_release_retains_work(){let mut job=receipt_fixture();let mut item=flight::ScenePointerRetirementFlight::from_source_owned(ScenePointerOwnerRetirement::new(owner(tree::NodeKey::Positional(1,2))));let denied=RetainedCloneGrant{maximum_release_bytes:0,..STOCK};job.turn(denied,|cx|cx.with_original_retirement(|cx|{assert!(!item.step_original(cx)?);Ok(())})).unwrap();assert!(item.is_pending());let mut turns=0;while item.is_pending(){turns+=1;assert!(turns<32);job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{item.step_original(cx)?;Ok(())})).unwrap();}drop(item);job.retire(STOCK);}
