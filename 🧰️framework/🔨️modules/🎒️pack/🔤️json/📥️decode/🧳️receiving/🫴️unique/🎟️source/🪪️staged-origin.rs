//! 🪪️ Source-bound ownership for the paid JSON output before source admission.
use semio_framework_value::{ValueError,retained_clone::StagedSourceAdmission,retirement::{RetireOwned,controlled::ControlledRetirement}};
use semio_framework_value_native_owned::native_decoding::OriginalSourceTurnIdentity;
use std::mem::size_of;

/// 🧳️ Retains the paid staged output and the Source that issued it.
pub struct OriginalJsonStagedSource<V:RetireOwned+Sync+Send+'static>{
 pub(super) owner:ControlledRetirement<StagedSourceAdmission<V,V>>,
 pub(super) origin:Option<OriginalSourceTurnIdentity>,
}
impl<V:RetireOwned+Sync+Send+'static> OriginalJsonStagedSource<V>{
 /// 🌱️ Creates a vacant owner without admitting a value.
 pub fn empty()->Self{Self{owner:ControlledRetirement::empty(),origin:None}}
 /// 📏️ Quotes the additional fixed moves for wrapping the session output and retaining its issuer.
 pub fn handoff_copy_bytes()->usize{size_of::<V>()+size_of::<StagedSourceAdmission<V,V>>()+size_of::<Option<StagedSourceAdmission<V,V>>>()+size_of::<Option<OriginalSourceTurnIdentity>>()}
 /// 🔐️ Accepts only a genuine turn issued by the Source that funded the handoff.
 pub fn validate_source(&self,current:Option<OriginalSourceTurnIdentity>)->Result<(),ValueError>{
  match (self.origin,current){(Some(origin),Some(current)) if origin.issuer()==current.issuer()=>Ok(()),_=>Err(ValueError::invariant("staged JSON output requires its issuing Source"))}
 }
 /// 🧹️ Reports whether all retained original custody has been retired.
 pub fn terminal_is_empty(&self)->bool{self.owner.terminal_is_empty()}
}
impl<V:RetireOwned+Sync+Send+'static> Default for OriginalJsonStagedSource<V>{fn default()->Self{Self::empty()}}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_framework_value_native_owned::OriginalSourceTurnIssuer;
 #[test]
 fn staged_origin_accepts_only_issuing_source(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("🪪️staged-origin.json")).unwrap();
  let issuer=OriginalSourceTurnIssuer::new();let foreign=OriginalSourceTurnIssuer::new();
  let first=issuer.issue().unwrap();let next=issuer.issue().unwrap();let other=foreign.issue().unwrap();
  let mut source=OriginalJsonStagedSource::<Vec<u8>>::empty();assert!(source.terminal_is_empty());source.origin=Some(first.identity());
  for case in fixture["cases"].as_array().unwrap(){let current=match case["source"].as_str().unwrap(){"same"=>Some(first.identity()),"next"=>Some(next.identity()),"foreign"=>Some(other.identity()),"missing"=>None,_=>panic!("fixture source")};assert_eq!(source.validate_source(current).is_ok(),case["accepted"].as_bool().unwrap(),"{}",case["name"]);}
 }
}
