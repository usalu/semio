//! 🧪️ Actual original capture keeps one registered typed issuer through aliasing, refusal and cancelled closure.
use super::*;
use semio_framework_job::{OriginalJobFixtureCaller,OriginalJobDecodeOwner,OriginalConstructionAdmission,OperationId,Generation,admit_original_construction_settled,original_construction_settled_turn_quote};
use semio_framework_value::{RetainedWorkOutcome,retirement::controlled::ControlledRetirement};

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:4096}}
fn retire<T:RetireOwned>(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,value:T){let mut owner=ControlledRetirement::retain(value);for _ in 0..65536{if owner.terminal_is_empty(){return;}caller.turn_with_decoder(grant(),decoder,|cx|cx.with_original_retirement(|cx|{let demand=owner.selected_demand(32768)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(32768,effect))?;Ok(())})).unwrap();}panic!("captured issuer fixture did not close");}
fn construct<O>(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,output:&mut Option<O>,demand:OriginalConstructionDemand,build:impl FnOnce()->(O,RetainedCloneProgress)){let mut admission=OriginalConstructionAdmission::default();let mut build=Some(build);let(quote,_)=original_construction_settled_turn_quote::<O>(demand,1).unwrap();for _ in 0..64{if caller.turn_with_decoder(quote,decoder,|cx|admit_original_construction_settled(cx,&mut admission,output,demand,1,|_,actual|{let built=build.take().unwrap()();if built.1.retained_capacity_bytes!=0&&actual.is_none(){*actual=Some(built.1.retained_capacity_bytes)}RetainedWorkOutcome{result:Ok(built),work:1}})).unwrap(){break}}while !admission.terminal_is_empty(){caller.turn_with_decoder(grant(),decoder,|cx|admission.retire_step(cx).map(drop)).unwrap();}assert!(output.is_some());}

#[test]
fn captured_window_mutation_uses_the_same_registered_factory(){
    let fixture:semio_framework_value::serde_json::Value=semio_framework_value::serde_json::from_str(include_str!("../fixture.json")).unwrap();assert_eq!(grant().maximum_copy_bytes,fixture["maximumCopyBytes"].as_u64().unwrap()as usize);
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(557),Generation(23),stock(),||Some(1),u64::MAX,1<<24);
    let mut decoder=caller.admitted_decoder();let mut factory:Option<Arc<dyn store::ArtifactOwnedValueRetirementFactory<i32>>>=None;
    let capacity=semio_framework_value::factory_arc_birth_bytes::<semio_framework_value::OwnedValueRetirementFactory<i32>>();let handle=size_of::<Arc<dyn store::ArtifactOwnedValueRetirementFactory<i32>>>();
    construct(&mut caller,&mut decoder,&mut factory,OriginalConstructionDemand{items:1,copy_bytes:handle,capacity_bytes:capacity,release_bytes:0,depth:1},||(Arc::new(semio_framework_value::OwnedValueRetirementFactory::<i32>::default())as Arc<dyn store::ArtifactOwnedValueRetirementFactory<i32>>,RetainedCloneProgress{copied_items:1,copied_bytes:handle,retained_capacity_bytes:capacity,..Default::default()}));let factory=factory.unwrap();
    let mut issuer=None;let capacity=CapturedWindowMutationIssuer::birth_bytes::<i32>();let size=size_of::<CapturedWindowMutationIssuer>();
    construct(&mut caller,&mut decoder,&mut issuer,OriginalConstructionDemand{items:1,copy_bytes:size,capacity_bytes:capacity,release_bytes:0,depth:1},||(CapturedWindowMutationIssuer::capture(factory.clone()),RetainedCloneProgress{copied_items:1,copied_bytes:size,retained_capacity_bytes:capacity,..Default::default()}));let issuer=issuer.unwrap();assert!(Arc::ptr_eq(issuer.factory::<i32>().unwrap(),&factory));assert!(issuer.factory::<u32>().is_err());
    let mut alias=None;construct(&mut caller,&mut decoder,&mut alias,OriginalConstructionDemand{items:1,copy_bytes:size,capacity_bytes:0,release_bytes:0,depth:1},||(issuer.clone(),RetainedCloneProgress{copied_items:1,copied_bytes:size,..Default::default()}));assert!(Arc::ptr_eq(alias.as_ref().unwrap().factory::<i32>().unwrap(),&factory));
    caller.cancel().cancel_now();retire(&mut caller,&mut decoder,issuer);retire(&mut caller,&mut decoder,alias.unwrap());let factory:Arc<dyn semio_framework_value::FactoryRetirement>=factory;retire(&mut caller,&mut decoder,semio_framework_value::FactoryAuthority::new(factory));while !decoder.terminal_is_empty(){caller.turn(stock(),|cx|cx.with_original_retirement(|cx|{let d=decoder.retirement_demands(32768)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}caller.retire(stock());
}

#[test]
fn a_shared_captured_issuer_alias_retires_cold_and_a_sole_one_keeps_its_ladder(){
    let fixture:semio_framework_value::serde_json::Value=semio_framework_value::serde_json::from_str(include_str!("../fixture.json")).unwrap();
    let factory:Arc<dyn store::ArtifactOwnedValueRetirementFactory<i32>>=Arc::new(semio_framework_value::OwnedValueRetirementFactory::<i32>::default());
    let issuer=CapturedWindowMutationIssuer::capture(factory);let alias=issuer.clone();
    assert_eq!(alias.retirement_cold_bytes().map(|bytes|bytes as u64),fixture["coldAliasQuote"].as_u64());
    let(released,allocation)=semio_framework_trace::observe_heap_allocations_on_this_thread(||alias.retirement_cold_release().ok().expect("a shared alias retires cold"));
    assert_eq!((released as u64,allocation.requested_bytes,allocation.released_bytes),(fixture["coldAliasQuote"].as_u64().unwrap(),0,0));
    assert!(issuer.retirement_cold_bytes().is_none()&&fixture["coldSoleQuote"].is_null());
    assert!(issuer.retirement_cold_release().err().is_some());
}
