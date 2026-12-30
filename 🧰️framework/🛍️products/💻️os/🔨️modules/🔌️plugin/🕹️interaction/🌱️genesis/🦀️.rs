//! 🌱️ The framework interaction lane declares its actual empty native State, intrinsic Pack wire and retirement catalog.
use semio_os_kernel as store;
use semio_plugin_store_lifecycle::original_store_genesis::{OriginalStoreGenesisOwner,OriginalFixedStoreInitial,FixedStoreInitial};
use semio_framework_value::{RetirementDemand,RetainedCloneGrant,RetainedCloneProgress,ValueError,ValueRefusalKind};
use std::mem::size_of;
struct EmptyInteraction;
impl semio_framework_dsl_record::native_encoding::FieldProjectionSource for EmptyInteraction{
    fn projection_view_funded<'a>(&'a self,path:&[usize],effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<semio_framework_dsl_record::native_encoding::FieldProjectionView<'a>>,semio_framework_value::ValueError>{if !semio_framework_dsl_record::native_encoding::pay_projection_work(<Self as semio_framework_dsl_record::native_encoding::FieldProjectionSource>::projection_work_demand(self,path)?,effect)?{return Ok(None)}<Self as semio_framework_dsl_record::native_encoding::FieldProjectionSource>::projection_view(self,path).map(Some)}
    fn projection_key_view_funded<'a>(&'a self,path:&[usize],index:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<semio_framework_dsl_record::native_encoding::TextReadView<'a>>,semio_framework_value::ValueError>{if !semio_framework_dsl_record::native_encoding::pay_projection_work(<Self as semio_framework_dsl_record::native_encoding::FieldProjectionSource>::projection_key_work_demand(self,path,index)?,effect)?{return Ok(None)}<Self as semio_framework_dsl_record::native_encoding::FieldProjectionSource>::projection_key_view(self,path,index).map(Some)}

 fn projection_work_demand(&self,_path:&[usize])->Result<u64,ValueError>{Ok(1)}
 fn projection_key_work_demand(&self,_path:&[usize],_index:usize)->Result<u64,ValueError>{Ok(1)}
 fn projection_view(&self,path:&[usize])->Result<semio_framework_dsl_record::native_encoding::FieldProjectionView<'_>,ValueError>{use semio_framework_dsl_record::native_encoding::FieldProjectionView as V;match path{[]=>Ok(V::Record(&[1])),[0]=>Ok(V::IntrinsicObject(4)),[0,index]if *index<4=>Ok(V::IntrinsicObject(0)),_=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"empty native interaction genesis path differs"))}}
 fn projection_key(&self,path:&[usize],index:usize)->Result<&str,ValueError>{if path==[0]{["activeGranularity","activeMode","hover","selection"].get(index).copied().ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"empty native interaction key differs"))}else{Err(ValueError::literal(ValueRefusalKind::InvalidValue,"empty native interaction key path differs"))}}
}
/// 🧰️ Empty interaction admission has a real retirement catalog and no operation replay or publication authority.
pub struct InteractionCatalog;
impl store::os_store::document_store_owners::DocumentStoreOwnerProducer<store::InteractionState,crate::mutations::InteractionConfigMutation> for InteractionCatalog{
 fn source_demands()->Result<RetirementDemand,ValueError>{store::os_store::document_store_owners::bounded_artifact_store_owners_source_demands::<store::InteractionState,crate::mutations::InteractionConfigMutation>()}
 fn admit_sources(grant:RetainedCloneGrant)->Result<(store::os_store::document_store_owners::DocumentStoreOwners<store::InteractionState,crate::mutations::InteractionConfigMutation>,RetainedCloneProgress),store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<store::InteractionState,crate::mutations::InteractionConfigMutation>>{store::os_store::document_store_owners::bounded_artifact_store_owners(grant)}
}
/// 🕹️ The framework's actual empty interaction source agrees with its existing native Pack wire.
pub struct InteractionGenesis;
impl OriginalStoreGenesisOwner for InteractionGenesis{
 type State=store::InteractionState;type Mutation=crate::mutations::InteractionConfigMutation;type Catalog=InteractionCatalog;type Initial=FixedStoreInitial<Self>;
 const SCHEMA:&'static str="framework.interaction";const MAXIMUM_INITIAL_PACK_BYTES:usize=4096;
 fn identity_parts<'a>(label:&'a str)->[&'a str;4]{["","","",label]}
 fn history_shape()->store::HistoryShape{store::HistoryShape::Config}
 fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),ValueError>{if !state.active_granularity.is_empty()||!state.active_mode.is_empty()||!state.hover.is_empty()||!state.selection.is_empty(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"native empty interaction source retains authored empty maps"))}use semio_framework_dsl_record::{BorrowedRecordSpec,BorrowedFieldSpec,BorrowedShape,RecordLayout};const FIELDS:&[BorrowedFieldSpec]=&[BorrowedFieldSpec::new(1,"value",BorrowedShape::Value)];Ok((&EmptyInteraction,BorrowedRecordSpec{keyword:None,layout:RecordLayout::Lines,fields:FIELDS}))}
}
impl OriginalFixedStoreInitial for InteractionGenesis{type State=store::InteractionState;
 fn initial_state_demands()->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:2*size_of::<Self::State>(),depth:1,..Default::default()})}
 fn initial_state(grant:RetainedCloneGrant)->Result<(Self::State,RetainedCloneProgress),ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original empty interaction source is unfunded"))}Ok((Self::State::default(),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
}

#[cfg(test)]
mod projection_work_tests {
 use super::*;
 use semio_framework_dsl_record::native_encoding::FieldProjectionSource;
 #[test]
 fn empty_interaction_quotes_fixed_projection_work(){
  let source=EmptyInteraction;
  for path in [&[][..],&[0][..],&[0,3][..],&[usize::MAX,0,1][..]]{assert_eq!(source.projection_work_demand(path).unwrap(),1);assert_eq!(source.projection_key_work_demand(path,usize::MAX).unwrap(),1);}
  assert!(source.projection_view(&[usize::MAX,0,1]).is_err());
  assert!(source.projection_key(&[0],usize::MAX).is_err());
 }
 #[test]
 fn funded_projection_admits_exact_work_and_denies_before_invalid_paths(){
  use semio_framework_value::retained_clone::RetainedCloneGrant;
  use semio_framework_value::testkit::AuthoringWallet;
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
  let mut wallet=AuthoringWallet::new(grant,1024);
  let source=EmptyInteraction;
  for key in [false,true]{
   let denied=wallet.run(grant,1-1,|effect|if key{source.projection_key_view_funded(&[1],0,effect).map(|view|view.is_some())}else{source.projection_view_funded(&[1],effect).map(|view|view.is_some())}).unwrap().unwrap();
   assert!(!denied.output.unwrap());assert_eq!(denied.performed,0);
   let ready=wallet.run(grant,1,|effect|if key{source.projection_key_view_funded(&[0],0,effect).map(|view|view.is_some())}else{source.projection_view_funded(&[0],effect).map(|view|view.is_some())}).unwrap().unwrap();
   assert!(ready.output.unwrap());assert_eq!(ready.performed,1 as u128);
   let refused=wallet.run(grant,1,|effect|if key{source.projection_key_view_funded(&[1],0,effect).map(|view|view.is_some())}else{source.projection_view_funded(&[1],effect).map(|view|view.is_some())}).unwrap().unwrap();
   assert_eq!(refused.output.unwrap_err().kind,ValueRefusalKind::InvalidValue);assert_eq!(refused.performed,1 as u128);
  }
 }

}
