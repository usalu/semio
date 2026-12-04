"""🧪 Exercise actual single content-type routing and independently round-trip resulting OPC manifests."""
from pathlib import Path
import json
import shutil
import subprocess
import tempfile
from openpyxl.packaging.manifest import FileExtension, Manifest, Override
from openpyxl.xml.functions import fromstring, tostring

ticket = Path(__file__).parent
fixture = json.loads((ticket / 'xlsx-opc-single-content-type.json').read_text())
source = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/📦️opc/🔺️diff/🦀️.rs').read_text()
start = source.find('/// 📋 The content-type list targeted')
end = source.find('/// 🔗 One relationship-row edit inside an existing owner.')
owner = source[start:end] if 0 <= start < end else ''
xlsx_source = (Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")/'🧬️schema/🔺️diff/🦀️.rs').read_text()
proof_path=(Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/📦️opc/🔺️diff/🧳️retained/retained-content-type.rs')).resolve()
proof=proof_path.read_text().replace('\"content-type-remove.rs\"',json.dumps(str(proof_path.with_name('content-type-remove.rs')),ensure_ascii=False))
post_check=proof_path.with_name('content-type-post.rs').read_text()
move_plan=proof_path.with_name('content-type-apply.rs').read_text().replace('\"content-type-apply-authored.rs\"',json.dumps(str(proof_path.with_name('content-type-apply-authored.rs')),ensure_ascii=False))
tracking=proof_path.with_name('tracked-post.rs')
receipt=(Path('🧰️framework/🔨️modules/🌱️value/🛬️decode/📬️outcome/🛬️receiving/📦️effect/🦀️.rs')).read_text()
receipt=receipt[receipt.index('/// 🪪 Names the construction'):receipt.index('/// 🧾️ Borrows an original Post whose completion')]

opc_change = xlsx_source[xlsx_source.index('impl OpcContentTypePreflightSource for XlsxDiff {'):xlsx_source.index('impl protocol::ColdMutationDiff<XlsxSnapshot> for XlsxDiff')]
apply_impl = xlsx_source[xlsx_source.index('    fn apply(&self, unpublished: &mut XlsxSnapshot,'):xlsx_source.index('impl DiffAlgebra<XlsxSnapshot> for XlsxDiff')]
apply_impl = apply_impl.replace('protocol::ApplyCapability', 'ApplyCapability')

rust = r'''
#[derive(Clone, Copy)] struct ApplyCapability;
#[derive(Debug)] struct MutationApplyError;
impl MutationApplyError {
 fn under<const N:usize>(self, _: [&str; N])->Self { self }
 fn new(_: &str, _: String)->Self { Self }
}
#[derive(Clone,Default)] pub struct OpcContentTypes { defaults: Vec<(String,String)>, overrides: Vec<(String,String)> }
fn content_type_rows(rows:&[(String,String)])->Vec<Row>{rows.iter().map(|(name,ty)|Row{name:name.clone(),content_type:ty.clone()}).collect()}
fn content_type_entries(rows:Vec<Row>)->Vec<(String,String)>{rows.into_iter().map(|row|(row.name,row.content_type)).collect()}

#[derive(Clone, Default)] struct OpcContentTypeInsertion { index: usize, row: Row }
#[derive(Clone, Default)] struct OpcContentTypeRemoval { id: String, index: usize }
#[derive(Clone, Default)] struct OpcContentTypeRelocation { id: String, from: usize, to: usize }
#[derive(Clone, Default)] struct OpcContentTypeModification { id: String, patch: Patch }
#[derive(Clone, Default)] struct Row { name: String, content_type: String }
#[derive(Clone, Default)] struct Patch { content_type: Option<String> }
#[derive(Clone, Default)] struct OpcContentTypeEntriesDelta {
 removed: Vec<OpcContentTypeRemoval>, inserted: Vec<OpcContentTypeInsertion>,
 moved: Vec<OpcContentTypeRelocation>, modified: Vec<OpcContentTypeModification>,
}
impl OpcContentTypeEntriesDelta {
 fn commit_onto(&self, base: &[Row], _: ApplyCapability)->Result<Vec<Row>,MutationApplyError>{
  let mut rows=base.to_vec();
  if let [row]=&self.inserted[..] { if row.index>rows.len(){return Err(MutationApplyError)} rows.insert(row.index,row.row.clone()); }
  if let [row]=&self.removed[..] { if rows.get(row.index).map(|r|&r.name)!=Some(&row.id){return Err(MutationApplyError)} rows.remove(row.index); }
  if let [row]=&self.modified[..] { rows.iter_mut().find(|r|r.name==row.id).ok_or(MutationApplyError)?.content_type=row.patch.content_type.clone().ok_or(MutationApplyError)?; }
  if let [row]=&self.moved[..] { if row.to>=rows.len()||rows.get(row.from).map(|r|&r.name)!=Some(&row.id){return Err(MutationApplyError)} let old=rows.remove(row.from); rows.insert(row.to,old); }
  Ok(rows)
 }
}
#[derive(Clone, Default)] struct OpcContentTypesDiff { defaults: Option<OpcContentTypeEntriesDelta>, overrides: Option<OpcContentTypeEntriesDelta> }
#[derive(Clone, Default)] struct OpcDiff { comment: Option<String>, content_types: Option<OpcContentTypesDiff>, parts: Option<()>, relationships: Option<()> }
OWNER
extern crate self as semio_framework_value;
#[derive(Clone,Copy,Debug)] struct ValueError;
impl ValueError { fn invariant(_: &str)->Self{Self} fn literal(_: ValueRefusalKind,_:&str)->Self{Self} fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}fn retained_progress(&self)->RetainedCloneProgress{Default::default()} }
enum ValueRefusalKind { InvalidValue }
#[derive(Clone,Copy)] struct Grant{maximum_copy_bytes:usize,maximum_capacity_bytes:usize,maximum_release_bytes:usize}
#[derive(Clone,Copy,Default)] struct RetirementDemand { copy_bytes:usize, capacity_bytes:usize, depth:usize, release_bytes:usize }
#[derive(Clone,Copy,Default)] struct RetainedCloneProgress { copied_items:usize, copied_bytes:usize, retained_capacity_bytes:usize, released_bytes:usize }
impl RetainedCloneProgress{fn checked_add(self,other:Self)->Result<Self,ValueError>{Ok(Self{copied_items:self.copied_items+other.copied_items,copied_bytes:self.copied_bytes+other.copied_bytes,retained_capacity_bytes:self.retained_capacity_bytes+other.retained_capacity_bytes,released_bytes:self.released_bytes+other.released_bytes})}fn saturating_add(self,other:Self)->Self{Self{copied_items:self.copied_items+other.copied_items,copied_bytes:self.copied_bytes+other.copied_bytes,retained_capacity_bytes:self.retained_capacity_bytes+other.retained_capacity_bytes,released_bytes:self.released_bytes+other.released_bytes}}}
#[derive(Clone,Copy)] enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
impl RetainedCloneStep { fn progress(&self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>*p}} }
enum RetainedDiffPreflightAdvance { Progress(RetainedCloneProgress), Ready(RetainedCloneProgress,bool) }
extern crate self as semio_os_kernel;
extern crate self as semio_s_artifact_stdio_zip;
pub mod opc { pub use crate::OpcContentTypes; pub use crate::OpcRelationshipOwners; pub mod diff { pub use crate::OpcContentTypeList; use crate::OpcContentTypes; pub mod retained_content_type {pub use crate::proof::*;} pub mod content_type_post {pub(crate) use crate::content_type_post::*;} } }
mod content_type_post {
CONTENT_TYPE_POST
}

struct RetainedWorkOutcome<T> { result:Result<T,ValueError>, work:u128 }
#[derive(Clone,Copy)] struct WorkTurn(u64);
impl WorkTurn { fn issuer(self)->retained_clone::OriginalSourceTurnIssuerIdentity{retained_clone::OriginalSourceTurnIssuerIdentity(self.0)} }
struct RetainedAllocationEffect<'a> { actual:Option<usize>, grant:usize, remaining:u64, done:u128, issuer:u64, stamp:Option<u64>, scope:std::marker::PhantomData<&'a()> }
impl RetainedAllocationEffect<'_> {
 fn grant(&self)->Grant{Grant{maximum_copy_bytes:self.grant,maximum_capacity_bytes:self.grant,maximum_release_bytes:self.grant}}fn actual(&mut self)->&mut Option<usize>{&mut self.actual}
 fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)}
 fn performed_work(&self)->u128{self.done}
 fn performed(&mut self,work:u64)->Result<bool,ValueError>{if self.remaining<work{return Ok(false)} self.remaining-=work;self.done+=work as u128;Ok(true)}
 fn work_source_turn(&self)->Option<WorkTurn>{Some(WorkTurn(self.issuer))}
 fn construction_action(&self)->Option<OriginalConstructionActionIdentity>{self.stamp.map(OriginalConstructionActionIdentity)}
 fn work_identity(&self)->WorkIdentity{WorkIdentity(self.stamp.unwrap_or(0)+1)}

}
mod retained_clone {
 pub use super::OriginalConstructionAcceptStatus;
 #[derive(Clone,Copy,PartialEq,Eq)] pub struct OriginalSourceTurnIssuerIdentity(pub u64);
 pub struct RetainedCloneRef<'a,T>{pub data:&'a T,pub id:(u64,usize,usize,usize)}
 impl<T> Copy for RetainedCloneRef<'_,T>{}
 impl<T> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}
 impl<'a,T> RetainedCloneRef<'a,T>{pub fn projection_demand<U>()->crate::RetirementDemand{crate::RetirementDemand{copy_bytes:8,depth:1,..Default::default()}}pub fn projection_work_demand(n:u64)->Result<u64,crate::ValueError>{Ok(n+5)}pub fn project_paid<U>(self,field:usize,n:u64,w:u64,_:crate::Grant,f:impl FnOnce(&'a T)->crate::RetainedWorkOutcome<&'a U>)->crate::RetainedWorkOutcome<Option<(RetainedCloneRef<'a,U>,crate::RetainedCloneProgress)>>{let result=f(self.data);crate::RetainedWorkOutcome{result:result.result.map(|data|Some((RetainedCloneRef{data,id:(self.id.0,self.id.1,field,n as usize)},crate::RetainedCloneProgress{copied_items:1,copied_bytes:8,..Default::default()}))),work:if result.work==n as u128{w as u128}else{0}}}pub fn get(self)->&'a T{self.data} pub fn reference_identity(self)->(u64,usize,usize,usize){self.id}}
 pub fn retained_clone_grant_admits(grant:super::Grant,demand:super::RetirementDemand)->bool{grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes}
}
#[derive(Clone,Copy,PartialEq,Eq)] struct OriginalConstructionActionIdentity(u64);
#[derive(Clone,Copy,PartialEq,Eq)] struct OriginalWorkActionIdentity(u64);
#[derive(Clone,Copy,PartialEq,Eq)] struct OriginalWorkBindingIdentity(u64);
impl OriginalWorkBindingIdentity{fn from_effect(effect:&RetainedAllocationEffect<'_>)->Self{Self(effect.issuer)}}
struct WorkIdentity(u64);
impl WorkIdentity{fn action_identity(self)->OriginalWorkActionIdentity{OriginalWorkActionIdentity(self.0)}}
#[derive(Clone,Copy,PartialEq,Eq)] pub enum OriginalConstructionAcceptStatus{Accepted,Refused}
mod native_decoding {
 use super::*;
 use crate as control;
 pub struct OriginalConstructionPostProof<'a>(pub u64,pub u64,pub u64,pub OriginalConstructionAcceptStatus,pub std::marker::PhantomData<&'a()>);
 impl OriginalConstructionPostProof<'_>{
  fn action_identity(&self)->OriginalConstructionActionIdentity{OriginalConstructionActionIdentity(self.0)}
  fn work_binding(&self)->OriginalWorkBindingIdentity{OriginalWorkBindingIdentity(self.1)}
  fn work_action(&self)->OriginalWorkActionIdentity{OriginalWorkActionIdentity(self.2)}
  pub fn status(&self)->OriginalConstructionAcceptStatus{self.3}
 }
 POST_IDENTITY
}
mod proof { PROOF_SOURCE }
use proof as retained_content_type;
#[path = "PROJECTION_PATH"] mod content_type_projection;
#[path = "ROW_PATH"] mod content_type_row;
#[path = "EDIT_PATH"] mod content_type_edit;
#[path = "GROWTH_PATH"] mod content_type_growth;
#[path = "TRACKING"] mod tracked_post;
mod content_type_apply { MOVE_PLAN }

fn effect(grant:usize,remaining:u64,issuer:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{actual:None,grant,remaining,done:0,issuer,stamp:None,scope:Default::default()}}
use proof::{OpcContentTypePreflight,OpcContentTypeIndexEdit,OpcContentTypePreflightSource};
#[derive(Clone,Default)] struct OpcPackage { content_types: OpcContentTypes, bytes: Vec<u8>, relationships: OpcRelationshipOwners }
#[derive(Clone,Default)] pub struct OpcRelationshipOwners;
struct OpcRelationshipChange<'a>(std::marker::PhantomData<&'a str>);
impl OpcRelationshipChange<'_>{fn swap(&mut self,_:&mut OpcPackage)->Result<(),MutationApplyError>{unreachable!()}}
impl OpcDiff{fn stage_existing_relationship_edit(&self,_:&OpcPackage,_:ApplyCapability)->Result<Option<OpcRelationshipChange<'_>>,MutationApplyError>{Ok(None)}fn stage_relationship_owners(&self,_:&OpcPackage,_:ApplyCapability)->Result<Option<OpcRelationshipOwners>,MutationApplyError>{Ok(None)}}

#[derive(Clone,Default)] struct Part { path: String }
struct PartChange { id: String }
struct PartsDelta { modified: Vec<PartChange> }
impl PartsDelta {
 fn stage_modifications(&self,_:&[Part],_:ApplyCapability)->MutationApplyResult<Option<Vec<(usize,Part)>>>{unreachable!()}
 fn commit_onto(&self,_:&[Part],_:ApplyCapability)->MutationApplyResult<Vec<Part>>{unreachable!()}
}
type MutationApplyResult<T> = Result<T,MutationApplyError>;
fn refresh_unique_count(_: &Part,_:&mut Part){}
struct XlsxSnapshot { opc: OpcPackage, xml_parts: Vec<Part>, refuse: bool }
struct XlsxDiff { opc: Option<OpcDiff>, xml_parts: Option<PartsDelta> }
impl XlsxSnapshot { fn validate_authority(&self)->Result<(),&'static str>{if self.refuse{Err("invalid")}else{Ok(())}} }
impl OpcDiff { fn commit_into(&self,_:&mut OpcPackage,_:ApplyCapability)->MutationApplyResult<()>{panic!("whole package fallback for single row")} }
XLSX_CHANGE
impl XlsxDiff {
XLSX_APPLY
fn classify(diff: &OpcDiff, rows: &OpcContentTypes)->Result<Option<OpcContentTypeIndexEdit>,ValueError>{
 let source=retained_clone::RetainedCloneRef{data:rows,id:(1,0,1,1)};
 let patch=retained_clone::RetainedCloneRef{data:diff,id:(2,0,2,2)};
 let denied=OpcContentTypePreflight::begin(patch,source,&mut effect(OpcContentTypePreflight::birth_demand().copy_bytes-1,1,9));
 assert!(denied.result.unwrap().is_none());assert_eq!(denied.work,0);
 let mut owner=OpcContentTypePreflight::begin(patch,source,&mut effect(usize::MAX,1,9)).result.unwrap().unwrap();
 assert!(owner.authorized(patch,source,&effect(usize::MAX,1,9)).unwrap().is_none());
 for _ in 0..2048 {
  let(q,w)=owner.quote(1);
  if w==0{return owner.authorized(patch,source,&effect(usize::MAX,1,9))}
  let acknowledged=owner.advance(patch,source,1,&mut effect(q.copy_bytes,w,9));
  assert_eq!(acknowledged.work,w as u128);
  acknowledged.result?;
 }
 panic!("content-type scan did not finish")
}
fn prove_coordinates() {
 let only = |over, delta| OpcDiff {
  content_types: Some(if over { OpcContentTypesDiff{defaults:None,overrides:Some(delta)} } else { OpcContentTypesDiff{defaults:Some(delta),overrides:None} }),
  ..Default::default()
 };
 let mut rows=OpcContentTypes {defaults:vec![("xml".into(),"type/xml".into()),("bin".into(),"type/bin".into())],overrides:vec![("/a.xml".into(),"type/a".into())]};
 let insert=|name:&str,index|OpcContentTypeEntriesDelta{inserted:vec![OpcContentTypeInsertion{index,row:Row{name:name.into(),content_type:"type/new".into()}}],..Default::default()};
 let remove=|name:&str,index|OpcContentTypeEntriesDelta{removed:vec![OpcContentTypeRemoval{id:name.into(),index}],..Default::default()};
 let move_row=|from,to|OpcContentTypeEntriesDelta{moved:vec![OpcContentTypeRelocation{id:"bin".into(),from,to}],..Default::default()};
 assert!(classify(&only(false,insert("XML",0)),&rows).is_err());
 assert!(classify(&only(false,insert("other",3)),&rows).is_err());
 assert!(classify(&only(false,remove("bin",0)),&rows).is_err());
 assert!(classify(&only(false,remove("BIN",1)),&rows).is_err());
 assert!(classify(&only(false,move_row(0,1)),&rows).is_err());
 assert!(classify(&only(false,move_row(1,2)),&rows).is_err());
 assert_eq!(classify(&only(true,insert("/A.xml",1)),&rows).unwrap(),Some(OpcContentTypeIndexEdit::Insert(1)));
 rows.defaults.push(("bin".into(),"type/duplicate".into()));
 assert!(classify(&only(false,remove("bin",1)),&rows).is_err());
 let name=format!("/xl/{}.xml","é".repeat(155));
 rows.overrides.push((name.clone(),"type/large".into()));
 assert_eq!(classify(&only(true,remove(&name,1)),&rows).unwrap(),Some(OpcContentTypeIndexEdit::Remove(1)));
}
fn prove_paid_move() {
 let root=OpcContentTypes{overrides:["/A.xml","/B.xml","/C.xml","/D.xml"].into_iter().map(|key|(key.into(),"type/xml".into())).collect(),..Default::default()};
 let d=OpcDiff{content_types:Some(OpcContentTypesDiff{defaults:None,overrides:Some(OpcContentTypeEntriesDelta{moved:vec![OpcContentTypeRelocation{id:"/D.xml".into(),from:3,to:0}],..Default::default()})}),..Default::default()};
 let base=retained_clone::RetainedCloneRef{data:&root,id:(31,0,1,1)};
 let patch=retained_clone::RetainedCloneRef{data:&d,id:(32,0,2,2)};
 let mut plan=OpcContentTypePreflight::begin(patch,base,&mut effect(usize::MAX,1,9)).result.unwrap().unwrap();
 while plan.quote(1).1!=0 {let(q,w)=plan.quote(1); plan.advance(patch,base,1,&mut effect(q.copy_bytes,w,9)).result.unwrap();}
 let mut post=root.clone();
 let mut foreign=post.clone();
 let original=post.overrides.iter().map(|row| row.0.as_ptr()).collect::<Vec<_>>();
 let backing=post.overrides.as_ptr();
 let mut checked=None;
 let post_ref=retained_clone::RetainedCloneRef{data:&post,id:(33,0,3,3)};
 loop {
  let step=opc::diff::content_type_post::OpcContentTypePostCheck::advance(&mut checked,&plan,patch,base,post_ref,2,&mut effect(usize::MAX,3,9)).unwrap();
  if matches!(step,RetainedCloneStep::Complete(_)){break}
 }
 let checked=checked.unwrap();
 let q=proof::OpcContentTypeMove::birth_demand();
 assert!(plan.begin_move(&checked,patch,base,&post,&mut effect(q.copy_bytes-1,1,9)).result.unwrap().is_none());
 let mut movement=plan.begin_move(&checked,patch,base,&post,&mut effect(q.copy_bytes,1,9)).result.unwrap().unwrap();
 let (q,w)=movement.quote(false);
 assert!(movement.advance(&mut foreign,false,&mut effect(q.copy_bytes,w,9)).result.is_err());
 assert!(movement.advance(&mut post,false,&mut effect(q.copy_bytes,w,10)).result.is_err());
 assert_eq!(movement.advance(&mut post,false,&mut effect(q.copy_bytes,w-1,9)).work,0);
 assert_eq!(post.overrides.iter().map(|row| row.0.as_ptr()).collect::<Vec<_>>(),original);
 movement.advance(&mut post,false,&mut effect(q.copy_bytes,w,9)).result.unwrap();
 assert_eq!(post.overrides.iter().map(|row| row.0.as_ptr()).collect::<Vec<_>>(),vec![original[0],original[1],original[3],original[2]]);
 let(q,w)=movement.quote(true);
 assert!(matches!(movement.advance(&mut post,true,&mut effect(q.copy_bytes,w,9)).result.unwrap(),RetainedCloneStep::Complete(_)));
 assert_eq!(post.overrides.iter().map(|row| row.0.as_ptr()).collect::<Vec<_>>(),original);
 assert_eq!(post.overrides.as_ptr(),backing);
 assert!(movement.advance(&mut post,false,&mut effect(usize::MAX,64,9)).result.is_err());
 let mut movement=plan.begin_move(&checked,patch,base,&post,&mut effect(usize::MAX,1,9)).result.unwrap().unwrap();
 for _ in 0..3 {let(q,w)=movement.quote(false);movement.advance(&mut post,false,&mut effect(q.copy_bytes,w,9)).result.unwrap();}
 assert_eq!(post.overrides.iter().map(|row| row.0.as_ptr()).collect::<Vec<_>>(),vec![original[3],original[0],original[1],original[2]]);
 assert_eq!(post.overrides.as_ptr(),backing);
}
fn prove_tracked_content_type(status: OriginalConstructionAcceptStatus, remove: bool) {
 use content_type_apply::ContentTypePlan;
 use native_decoding::OriginalConstructionPostProof;
 let make_snapshot=||XlsxSnapshot{opc:OpcPackage{content_types:OpcContentTypes{overrides:["/A.xml","/B.xml","/C.xml","/D.xml"].into_iter().map(|name|(name.into(),"type/xml".into())).collect(),..Default::default()},bytes:vec![0;64],..Default::default()},xml_parts:vec![],refuse:false};
 let before=make_snapshot();
 let mut post=make_snapshot();
 let delta=if remove {
  OpcContentTypeEntriesDelta{removed:vec![OpcContentTypeRemoval{id:"/B.xml".into(),index:1}],..Default::default()}
 } else {
  OpcContentTypeEntriesDelta{moved:vec![OpcContentTypeRelocation{id:"/D.xml".into(),from:3,to:0}],..Default::default()}
 };
 let diff=XlsxDiff{xml_parts:None,opc:Some(OpcDiff{content_types:Some(OpcContentTypesDiff{defaults:None,overrides:Some(delta)}),..Default::default()})};
 let a=retained_clone::RetainedCloneRef{data:&before,id:(1,0,9,0)};
 let d=retained_clone::RetainedCloneRef{data:&diff,id:(2,0,8,0)};
 let mut wrong_post=make_snapshot();
 wrong_post.opc.content_types.overrides[2].1="type/changed".into();
 let wrong_post=retained_clone::RetainedCloneRef{data:&wrong_post,id:(4,0,10,0)};
 let mut wrong_plan=ContentTypePlan::default();
 let mut rejected=false;
 for _ in 0..128 {
  let(q,w)=wrong_plan.preflight_quote(2,3);
  match wrong_plan.preflight(d,a,wrong_post,2,3,&mut effect(q.copy_bytes,w,9)){
   Err(_) => { rejected=true; break; },
   Ok(RetainedDiffPreflightAdvance::Progress(_)) => {},
   Ok(RetainedDiffPreflightAdvance::Ready(_, _)) => panic!("a same-length different Post row cannot be admitted"),
  }
 }
 assert!(rejected);
 let original_post=retained_clone::RetainedCloneRef{data:&post,id:(3,0,10,0)};
 let mut plan=ContentTypePlan::default();
 let mut admitted=false;
 for _ in 0..128 {
  let(q,w)=plan.preflight_quote(2,3);
  if let RetainedDiffPreflightAdvance::Ready(_,ready)=plan.preflight(d,a,original_post,2,3,&mut effect(q.copy_bytes,w,9)).unwrap(){admitted=ready;break;}
 }
 assert!(admitted);
 for _ in 0..3 {
  assert!(plan.post_demand().is_none());
  let(q,w)=plan.commit_quote(d,&post).unwrap();
  assert!(matches!(plan.commit(d,a,&mut post,w,&mut effect(q.copy_bytes,w,9)).unwrap(),RetainedCloneStep::Progress(_)));
 }
 let(q,w)=plan.commit_quote(d,&post).unwrap();
 let(ack,ack_work)=plan.post_demand().unwrap();
 assert!(plan.commit(d,a,&mut post,w,&mut effect(q.copy_bytes,w,9)).is_err());
 let mut physical=effect(q.copy_bytes,w,9);physical.stamp=Some(4);
 assert!(matches!(plan.commit(d,a,&mut post,w,&mut physical).unwrap(),RetainedCloneStep::Complete(_)));
 assert!(plan.post_pending());
 let wrong=OriginalConstructionPostProof(4,9,6,OriginalConstructionAcceptStatus::Accepted,Default::default());
 assert!(plan.acknowledge(d,a,&post,&wrong,&mut effect(ack.copy_bytes,ack_work,9),false).is_err());
 assert!(plan.close(&mut effect(usize::MAX,1,9)).is_err());
 let correct=OriginalConstructionPostProof(4,9,5,status,Default::default());
 let denied=plan.acknowledge(d,a,&post,&correct,&mut effect(ack.copy_bytes-1,ack_work,9),false).unwrap();
 assert_eq!(denied.copied_bytes,0);assert!(plan.post_pending());
 let accepted=plan.acknowledge(d,a,&post,&correct,&mut effect(ack.copy_bytes,ack_work,9),false).unwrap();
 assert_eq!(accepted.copied_bytes,ack.copy_bytes);
 let changed_status=if status==OriginalConstructionAcceptStatus::Accepted{OriginalConstructionAcceptStatus::Refused}else{OriginalConstructionAcceptStatus::Accepted};
 let changed=OriginalConstructionPostProof(4,9,5,changed_status,Default::default());
 assert!(plan.acknowledge(d,a,&post,&changed,&mut effect(ack.copy_bytes,ack_work,9),true).is_err());
 let mut recovery=effect(ack.copy_bytes,0,9);
 assert_eq!(plan.acknowledge(d,a,&post,&correct,&mut recovery,true).unwrap().copied_bytes,ack.copy_bytes);
 assert_eq!(recovery.done,0);assert!(!plan.post_pending());
 if remove {
  let quote=plan.close_demand().unwrap();
  assert!(quote.release_bytes>=("type/xml".len()+"/B.xml".len()));
  let denied=plan.close(&mut effect(usize::MAX,0,9)).unwrap();
  assert_eq!(denied.progress().released_bytes,0);
  assert_eq!(plan.close_demand().unwrap().release_bytes,quote.release_bytes);
  let paid=plan.close(&mut effect(usize::MAX,1,9)).unwrap();
  assert_eq!(paid.progress().released_bytes,quote.release_bytes);
  assert!(!plan.empty());
 }
 plan.close(&mut effect(plan.close_demand().unwrap().copy_bytes,1,9)).unwrap();
 assert!(plan.empty());
 let expected:&[&str]=if remove { &["/A.xml","/C.xml","/D.xml"] } else { &["/D.xml","/A.xml","/B.xml","/C.xml"] };
 assert_eq!(post.opc.content_types.overrides.iter().map(|row| row.0.as_str()).collect::<Vec<_>>(),expected);
}
fn prove_paid_removal() {
 use opc::diff::content_type_post::OpcContentTypePostCheck;
 use proof::OpcContentTypeRemove;
 use retained_clone::RetainedCloneRef;
 for names in [vec!["xml"], vec!["xml","rels","png","bin"]] {
  for index in 0..names.len() {
   for cut in 0..=names.len()-index {
    let source=||OpcContentTypes{defaults:names.iter().map(|name|((*name).into(),format!("type/{name}"))).collect(),overrides:vec![("/a".into(),"type/a".into())]};
    let before=source();
    let mut post=source();
    let mut foreign_post=source();
    let backing=post.defaults.as_ptr();
    let unaffected=post.overrides.as_ptr();
    let original=post.defaults.iter().map(|r|(r.0.as_ptr(),r.1.as_ptr())).collect::<Vec<_>>();
    let edit=||OpcDiff{content_types:Some(OpcContentTypesDiff{defaults:Some(OpcContentTypeEntriesDelta{removed:vec![OpcContentTypeRemoval{id:names[index].into(),index}],..Default::default()}),overrides:None}),..Default::default()};
    let diff=edit();
    let before_ref=RetainedCloneRef{data:&before,id:(71,0,9,0)};
    let diff_ref=RetainedCloneRef{data:&diff,id:(72,0,8,0)};
    let post_ref=RetainedCloneRef{data:&post,id:(73,0,10,0)};
    let mut scan=OpcContentTypePreflight::begin(diff_ref,before_ref,&mut effect(usize::MAX,1,9)).result.unwrap().unwrap();
    while !scan.ready(){scan.advance(diff_ref,before_ref,2,&mut effect(usize::MAX,3,9)).result.unwrap();}
    let mut checked=None;
    let (d,w)=OpcContentTypePostCheck::quote(2);
    OpcContentTypePostCheck::advance(&mut checked,&scan,diff_ref,before_ref,post_ref,2,&mut effect(d.copy_bytes-1,w,9)).unwrap();
    assert!(checked.is_none());
    loop {
     if matches!(OpcContentTypePostCheck::advance(&mut checked,&scan,diff_ref,before_ref,post_ref,2,&mut effect(d.copy_bytes,w,9)).unwrap(),RetainedCloneStep::Complete(_)){break}
    }
    let checked=checked.unwrap();
    let foreign_diff=edit();
    let foreign_ref=RetainedCloneRef{data:&foreign_diff,id:(74,0,8,0)};
    let mut foreign_scan=OpcContentTypePreflight::begin(foreign_ref,before_ref,&mut effect(usize::MAX,1,9)).result.unwrap().unwrap();
    while !foreign_scan.ready(){foreign_scan.advance(foreign_ref,before_ref,2,&mut effect(usize::MAX,3,9)).result.unwrap();}
    assert!(OpcContentTypeRemove::begin(&foreign_scan,&checked,foreign_ref,before_ref,&post,&mut effect(usize::MAX,1,9)).result.is_err());
    assert!(OpcContentTypeRemove::begin(&scan,&checked,diff_ref,before_ref,&foreign_post,&mut effect(usize::MAX,1,9)).result.is_err());
    assert!(OpcContentTypeRemove::begin(&scan,&checked,diff_ref,before_ref,&post,&mut effect(OpcContentTypeRemove::birth_demand().copy_bytes-1,1,9)).result.unwrap().is_none());
    let mut removal=OpcContentTypeRemove::begin(&scan,&checked,diff_ref,before_ref,&post,&mut effect(usize::MAX,1,9)).result.unwrap().unwrap();
    for step in 0..cut {
     assert_eq!(removal.final_removal(),step==names.len()-index-1);
     let (d,w)=removal.quote(false);
     let positions=post.defaults.iter().map(|r|r.0.as_ptr()).collect::<Vec<_>>();
     assert_eq!(removal.advance(&mut post,false,&mut effect(d.copy_bytes,w-1,9)).work,0);
     assert_eq!(post.defaults.iter().map(|r|r.0.as_ptr()).collect::<Vec<_>>(),positions);
     assert!(removal.advance(&mut foreign_post,false,&mut effect(d.copy_bytes,w,9)).result.is_err());
     let outcome=removal.advance(&mut post,false,&mut effect(d.copy_bytes,w,9)).result.unwrap();
     assert_eq!(matches!(outcome,RetainedCloneStep::Complete(_)),step==names.len()-index-1);
    }
    if cut==names.len()-index {
     assert_eq!(removal.displaced().map(|r|(r.0.as_ptr(),r.1.as_ptr())),Some(original[index]));
     let mut expected=original.clone(); expected.remove(index);
     assert_eq!(post.defaults.iter().map(|r|(r.0.as_ptr(),r.1.as_ptr())).collect::<Vec<_>>(),expected);
     assert!(removal.check_removed(&post,&effect(usize::MAX,2,10)).is_err());
     assert!(removal.check_removed(&foreign_post,&effect(usize::MAX,2,9)).is_err());
    } else {
     assert!(removal.displaced().is_none());
    }
    loop {
     let(d,w)=removal.quote(true);
     if matches!(removal.advance(&mut post,true,&mut effect(d.copy_bytes,w,9)).result.unwrap(),RetainedCloneStep::Complete(_)){break}
    }
    assert!(removal.displaced().is_none());
    assert_eq!(post.defaults.as_ptr(),backing);
    assert_eq!(post.overrides.as_ptr(),unaffected);
    assert_eq!(post.defaults.iter().map(|r|(r.0.as_ptr(),r.1.as_ptr())).collect::<Vec<_>>(),original);
   }
  }
 }
}
fn main() {
 prove_paid_removal();
 for remove in [false,true] {
  prove_tracked_content_type(OriginalConstructionAcceptStatus::Accepted,remove);
  prove_tracked_content_type(OriginalConstructionAcceptStatus::Refused,remove);
 }
 prove_coordinates();
 prove_paid_move();
 let insert = OpcContentTypeInsertion{index:1,row:Row{name:"bin".into(),content_type:"type/bin".into()}};
 let remove = OpcContentTypeRemoval{id:"xml".into(),index:0};
 let update = OpcContentTypeModification{id:"/xl/a.xml".into(),patch:Patch{content_type:Some("type/new".into())}};
 let relocation = OpcContentTypeRelocation{id:"/xl/b.xml".into(),from:1,to:0};
 let types = |shape:&str, d:&mut OpcDiff| {
  let mut edits = OpcContentTypeEntriesDelta::default();
  match shape {
   "default-insert" => edits.inserted.push(insert.clone()),
   "default-remove" => edits.removed.push(remove.clone()),
   "override-update" => edits.modified.push(update.clone()),
   "override-move" => edits.moved.push(relocation.clone()),
   "mixed-edits" => { edits.inserted.push(insert.clone()); edits.removed.push(remove.clone()); },
   "two-removals" => { edits.removed.push(remove.clone()); edits.removed.push(remove.clone()); },
   "empty-modification" => edits.modified.push(OpcContentTypeModification{id:update.id.clone(),patch:Patch::default()}),
   "part-change" => { edits.inserted.push(insert.clone()); d.parts=Some(()); },
   "relationship-change" => { edits.inserted.push(insert.clone()); d.relationships=Some(()); },
   "comment-change" => { edits.inserted.push(insert.clone()); d.comment=Some("member".into()); },
   "both-lists" => {
    edits.inserted.push(insert.clone());
    return OpcContentTypesDiff{defaults:Some(edits.clone()),overrides:Some(edits)};
   },
   "empty" => {},
   _=>unreachable!(),
  }
  if shape.starts_with("override-") { OpcContentTypesDiff{defaults:None,overrides:Some(edits)} }
  else { OpcContentTypesDiff{defaults:Some(edits),overrides:None} }
 };
 for shape in SHAPES {
  let mut d=OpcDiff::default();
  d.content_types=Some(types(shape,&mut d));
  let base_defaults=vec![("xml".into(),"type/old".into()),("rels".into(),"type/rel".into())];
  let base_overrides=vec![("/xl/a.xml".into(),"type/old".into()),("/xl/b.xml".into(),"type/second".into())];
  let mut content_types=OpcContentTypes{defaults:base_defaults.clone(),overrides:base_overrides.clone()};
  let source=retained_clone::RetainedCloneRef{data:&content_types,id:(1,0,1,1)};
  let patch=retained_clone::RetainedCloneRef{data:&d,id:(2,0,2,2)};
  let mut owner=OpcContentTypePreflight::begin(patch,source,&mut effect(usize::MAX,1,9)).result.unwrap();
  assert_eq!(owner.is_some(),shape.starts_with("default-")||shape.starts_with("override-"));
  if let Some(owner)=&mut owner {
   let(q,w)=owner.quote(1);
   assert_eq!(owner.advance(patch,source,1,&mut effect(q.copy_bytes-1,w,9)).work,0);
   assert!(owner.advance(patch,source,1,&mut effect(q.copy_bytes,w,10)).result.is_err());
   let foreign=retained_clone::RetainedCloneRef{data:&content_types,id:(7,0,1,1)};
   assert!(owner.advance(patch,foreign,1,&mut effect(q.copy_bytes,w,9)).result.is_err());
   while owner.quote(1).1!=0 { let(q,w)=owner.quote(1);owner.advance(patch,source,1,&mut effect(q.copy_bytes,w,9)).result.unwrap(); }
   let expected=match shape{
    "default-insert"=>OpcContentTypeIndexEdit::Insert(1),
    "default-remove"=>OpcContentTypeIndexEdit::Remove(0),
    "override-update"=>OpcContentTypeIndexEdit::Modify(0),
    "override-move"=>OpcContentTypeIndexEdit::Move{from:1,to:0},
    _=>unreachable!(),
   };
   assert_eq!(owner.authorized(patch,source,&effect(usize::MAX,1,9)).unwrap(),Some(expected));
  }
  let default_identity=content_types.defaults.as_ptr();
  let override_identity=content_types.overrides.as_ptr();
  let mut change=d.stage_single_content_type_edit(&content_types,ApplyCapability).unwrap();
  assert_eq!(change.is_some(),shape.starts_with("default-")||shape.starts_with("override-"));
  if let Some(change)=&mut change {
   change.swap(&mut content_types);
   match shape {
    "default-insert" => assert_eq!(content_types.defaults[1],("bin".into(),"type/bin".into())),
    "default-remove" => assert_eq!(content_types.defaults,vec![("rels".into(),"type/rel".into())]),
    "override-update" => assert_eq!(content_types.overrides[0].1,"type/new"),
    "override-move" => assert_eq!(content_types.overrides[0].0,"/xl/b.xml"),
    _=>unreachable!(),
   }
   if shape.starts_with("override-"){assert_eq!(content_types.defaults.as_ptr(),default_identity)}
   else {assert_eq!(content_types.overrides.as_ptr(),override_identity)}
   change.swap(&mut content_types);
  }
  assert_eq!(content_types.defaults,base_defaults);
  assert_eq!(content_types.overrides,base_overrides);
  assert_eq!(content_types.defaults.as_ptr(),default_identity);
  assert_eq!(content_types.overrides.as_ptr(),override_identity);
  if change.is_some() {
   let diff = XlsxDiff{opc:Some(d.clone()),xml_parts:None};
   let mut xlsx=XlsxSnapshot{opc:OpcPackage{content_types,bytes:vec![0;65536],..Default::default()},xml_parts:vec![],refuse:true};
   let bytes=xlsx.opc.bytes.as_ptr();
   let source=retained_clone::RetainedCloneRef{data:&xlsx,id:(7,0,1,1)};
   let patch=retained_clone::RetainedCloneRef{data:&diff,id:(8,0,2,2)};
   let mut native=OpcContentTypePreflight::begin(patch,source,&mut effect(usize::MAX,1,9)).result.unwrap().unwrap();
   while native.quote(1).1!=0 { let(q,w)=native.quote(1);native.advance(patch,source,1,&mut effect(q.copy_bytes,w,9)).result.unwrap(); }
   assert!(native.authorized(patch,source,&effect(usize::MAX,1,9)).unwrap().is_some());
   let mixed=XlsxDiff{opc:diff.opc.clone(),xml_parts:Some(PartsDelta{modified:vec![]})};
   let mixed=retained_clone::RetainedCloneRef{data:&mixed,id:(9,0,2,2)};
   assert!(OpcContentTypePreflight::begin(mixed,source,&mut effect(usize::MAX,1,9)).result.unwrap().is_none());

   assert!(diff.apply(&mut xlsx,ApplyCapability).is_err());
   assert_eq!(xlsx.opc.content_types.defaults.as_ptr(),default_identity);
   assert_eq!(xlsx.opc.content_types.overrides.as_ptr(),override_identity);
   assert_eq!(xlsx.opc.bytes.as_ptr(),bytes);
   xlsx.refuse=false;
   diff.apply(&mut xlsx,ApplyCapability).unwrap();
   assert_eq!(xlsx.opc.bytes.as_ptr(),bytes);
   if shape.starts_with("override-"){assert_eq!(xlsx.opc.content_types.defaults.as_ptr(),default_identity)}
   else {assert_eq!(xlsx.opc.content_types.overrides.as_ptr(),override_identity)}
  }
  let typed=d.single_content_type_edit();
  match (shape,typed) {
   ("default-insert",Some((OpcContentTypeList::Defaults,OpcContentTypeEdit::Insert(row)))) => assert_eq!((row.index,row.row.name.as_str(),row.row.content_type.as_str()),(1,"bin","type/bin")),
   ("default-remove",Some((OpcContentTypeList::Defaults,OpcContentTypeEdit::Remove(row)))) => assert_eq!((row.index,row.id.as_str()),(0,"xml")),
   ("override-update",Some((OpcContentTypeList::Overrides,OpcContentTypeEdit::Modify(row)))) => assert_eq!((row.id.as_str(),row.patch.content_type.as_deref()),("/xl/a.xml",Some("type/new"))),
   ("override-move",Some((OpcContentTypeList::Overrides,OpcContentTypeEdit::Move(row)))) => assert_eq!((row.from,row.to,row.id.as_str()),(1,0,"/xl/b.xml")),
   ("empty"|"both-lists"|"mixed-edits"|"two-removals"|"empty-modification"|"part-change"|"relationship-change"|"comment-change",None) => {},
   _=>panic!("unexpected route for {shape}"),
  }
 }
}
'''.replace('OWNER', owner).replace('PROOF_SOURCE', proof).replace('CONTENT_TYPE_POST', post_check).replace('MOVE_PLAN', move_plan).replace('TRACKING',str(tracking)).replace('PROJECTION_PATH',str(proof_path.with_name('content-type-projection.rs'))).replace('ROW_PATH',str(proof_path.with_name('content-type-row.rs'))).replace('EDIT_PATH',str(proof_path.with_name('content-type-edit.rs'))).replace('GROWTH_PATH',str(proof_path.with_name('content-type-growth.rs'))).replace('POST_IDENTITY', receipt).replace('XLSX_CHANGE', opc_change).replace('XLSX_APPLY', apply_impl).replace('SHAPES', json.dumps([c['shape'] for c in fixture]))
import re
rust=re.sub(r'RetirementDemand \\{ copy_bytes:([^{}]*?), depth:([^{}]*?) \\}',r'RetirementDemand { copy_bytes:\1, depth:\2, ..Default::default() }',rust)
rust=rust.replace('struct RetirementDemand { copy_bytes:usize, capacity_bytes:usize, depth:usize, release_bytes:usize, ..Default::default() }','struct RetirementDemand { copy_bytes:usize, capacity_bytes:usize, depth:usize, release_bytes:usize }').replace('..Default::default(), ..Default::default()','..Default::default()')
with tempfile.TemporaryDirectory(prefix='opc-shape-', dir=ticket/'🗑️generated') as d:
    src=Path(d)/'law.rs'
    exe=Path(d)/'law'
    src.write_text(rust)
    subprocess.run([shutil.which('rustc'), '--edition=2021', '-Awarnings', str(src), '-o', str(exe)], check=True)
    subprocess.run([str(exe)], check=True)

for case in fixture:
    if 'rows' not in case:
        continue
    shape = case['shape']
    over = shape.startswith('override-')
    kind = Override if over else FileExtension
    entries = [kind(*v) for v in case['rows']]
    if shape == 'default-insert':
        entries.insert(1, kind('bin', 'type/bin'))
    elif shape == 'default-remove':
        entries.pop(0)
    elif shape == 'override-update':
        entries[0].ContentType = 'type/new'
    elif shape == 'override-move':
        entries.insert(0, entries.pop(1))
    manifest = Manifest(Override=entries if over else [], Default=[] if over else entries)
    reopened = Manifest.from_tree(fromstring(tostring(manifest.to_tree())))
    result = reopened.Override if over else reopened.Default
    assert [(e.PartName if over else e.Extension, e.ContentType) for e in result[:len(entries)]] == [tuple(v) for v in case['expect']]
move_entries = [Override('/'+letter+'.xml', 'type/xml') for letter in 'ABCD']
move_entries.insert(0, move_entries.pop(3))
reopened = Manifest.from_tree(fromstring(tostring(Manifest(Override=move_entries).to_tree())))
assert [entry.PartName for entry in reopened.Override] == ['/D.xml', '/A.xml', '/B.xml', '/C.xml']
print('Single OPC content-type routing and independent OpenPyXL manifests passed')
