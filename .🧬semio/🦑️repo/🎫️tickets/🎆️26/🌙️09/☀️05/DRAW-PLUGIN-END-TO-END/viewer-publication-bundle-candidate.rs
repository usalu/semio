//! 🧷 Candidate: atomically admit a paid completed payload with its captured artboard.
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};
use semio_s_artifact_draw_drawing_scene::{identity::SceneIdentity,preparation::DocumentScenePlan};

/// 🪪 Source and build of one completed scene.
#[derive(Clone,Copy)]
pub struct Stamp { pub source: SceneIdentity, pub build: u64, pub plan: usize }
impl Stamp {
 pub fn new(source:SceneIdentity,build:u64,plan:&DocumentScenePlan)->Self{Self{source,build,plan:std::ptr::from_ref(plan) as usize}}
 fn matches(self,other:Self)->bool{self.source.matches(other.source)&&self.build!=0&&self.build==other.build&&self.plan==other.plan}
}
/// 🖼️ Artboard captured while the producer held the source snapshot.
pub struct CapturedArtboard<T>{pub source:SceneIdentity,pub value:T}
/// 📦 A completed writer result tied to its source, build and plan.
pub struct CompletedPayload<T>{pub stamp:Stamp,pub value:T}
/// 🧷 The admitted values move together and retain their captured authority.
pub struct PublishedBundle<A,P>{stamp:Stamp,artboard:A,payload:P}
impl<A,P> PublishedBundle<A,P>{
 pub fn admit(artboard:CapturedArtboard<A>,payload:CompletedPayload<P>,current:Stamp,grant:RetainedCloneGrant)->Result<(Self,RetainedCloneProgress),(CapturedArtboard<A>,CompletedPayload<P>)>{
  if !payload.stamp.matches(current)||!artboard.source.matches(current.source)||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<std::mem::size_of::<Self>(){return Err((artboard,payload))}
  Ok((Self{stamp:current,artboard:artboard.value,payload:payload.value},RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Self>(),..Default::default()}))
 }
 pub fn borrow(&self,current:Stamp)->Option<(&A,&P)>{self.stamp.matches(current).then_some((&self.artboard,&self.payload))}
}
#[cfg(test)]
mod tests{
 use super::*;
 fn source(revision:u8)->SceneIdentity{SceneIdentity{instance:1,base:2,generation:3,revision:[revision;32]}}
 fn stamp(revision:u8,build:u64,plan:&DocumentScenePlan)->Stamp{Stamp::new(source(revision),build,plan)}
 fn grant(bytes:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()}}
 #[test]
 fn denies_mixed_revision_and_returns_originals(){
  let plan=DocumentScenePlan::default();let live=stamp(2,5,&plan);
  let a=CapturedArtboard{source:source(1),value:vec![10,20]};let p=CompletedPayload{stamp:live,value:String::from("new")};
  let (a,p)=match PublishedBundle::admit(a,p,live,grant(usize::MAX)){Err(v)=>v,Ok(_)=>panic!("mixed revision accepted")};
  assert_eq!(a.value,vec![10,20]);assert_eq!(p.value,"new");
 }
 #[test]
 fn refuses_unpaid_or_stale_without_losing_owners(){
  let plan=DocumentScenePlan::default();let s=stamp(1,5,&plan);
  let a=CapturedArtboard{source:source(1),value:7};let p=CompletedPayload{stamp:s,value:String::from("complete")};
  let (a,p)=match PublishedBundle::admit(a,p,s,grant(0)){Err(v)=>v,Ok(_)=>panic!("unpaid")};
  let (bundle,receipt)=match PublishedBundle::admit(a,p,s,grant(usize::MAX)){Ok(v)=>v,Err(_)=>panic!("valid refused")};
  assert_eq!(receipt.copied_items,1);assert_eq!(receipt.copied_bytes,std::mem::size_of_val(&bundle));
  assert_eq!(bundle.borrow(s).map(|(a,p)|(*a,p.as_str())),Some((7,"complete")));
  assert!(bundle.borrow(stamp(2,5,&plan)).is_none());
  assert!(bundle.borrow(stamp(1,6,&plan)).is_none());
  let other=DocumentScenePlan::default();assert!(bundle.borrow(stamp(1,5,&other)).is_none());
 }
}
