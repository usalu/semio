"""🧪 Exercise paid original relationship selection against an independent OPC XML round trip."""
from pathlib import Path
import json
import subprocess
from openpyxl.packaging.relationship import Relationship, RelationshipList
from openpyxl.xml.functions import fromstring, tostring

ticket = Path(__file__).parent
fixture = json.loads((ticket / 'zip-relationship-preflight-cases.json').read_text())
source = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/📦️opc/🔺️diff/🧳️retained/relationship-preflight.rs').resolve()
generated = ticket / '🗑️generated'
generated.mkdir(exist_ok=True)
for case in fixture:
    for _, ids in case['owners']:
        rows = RelationshipList([Relationship(Id=i, Type='urn:test', Target='target') for i in ids])
        parsed = RelationshipList.from_tree(fromstring(tostring(rows.to_tree())))
        assert [row.Id for row in parsed] == ids

rust = r'''
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_zip_opc;
#[derive(Clone,Copy,Debug)] pub struct ValueError;
impl ValueError { fn invariant(_: &str)->Self{Self} fn literal(_:ValueRefusalKind,_:&str)->Self{Self} fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self} }
pub enum ValueRefusalKind { InvalidValue }
#[derive(Clone,Copy,Default)] pub struct RetirementDemand { copy_bytes:usize, depth:usize }
#[derive(Clone,Copy,Default)] pub struct RetainedCloneProgress { copied_items:usize, copied_bytes:usize }
pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
pub struct RetainedWorkOutcome<T> { result:Result<T,ValueError>, work:u128 }
#[derive(Clone,Copy)] struct Turn(u64);
impl Turn { fn issuer(self)->retained_clone::OriginalSourceTurnIssuerIdentity{retained_clone::OriginalSourceTurnIssuerIdentity(self.0)} }
pub struct RetainedAllocationEffect<'a> { grant:usize, remaining:u64, done:u128, issuer:u64, phantom:std::marker::PhantomData<&'a ()> }
impl RetainedAllocationEffect<'_> {
 fn grant(&self)->usize{self.grant}
 fn performed(&mut self,n:u64)->Result<bool,ValueError>{if self.remaining<n{return Ok(false)} self.remaining-=n;self.done+=n as u128;Ok(true)}
 fn performed_work(&self)->u128{self.done}
 fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)}
 fn work_source_turn(&self)->Option<Turn>{Some(Turn(self.issuer))}
}
pub mod retained_clone {
 #[derive(Clone,Copy,PartialEq,Eq)] pub struct OriginalSourceTurnIssuerIdentity(pub u64);
 pub struct RetainedCloneRef<'a,T>{pub data:&'a T,pub id:(u64,usize,usize,usize)}
 impl<T> Copy for RetainedCloneRef<'_,T>{}
 impl<T> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}
 impl<'a,T> RetainedCloneRef<'a,T>{pub fn get(self)->&'a T{self.data} pub fn reference_identity(self)->(u64,usize,usize,usize){self.id}}
 pub fn retained_clone_grant_admits(g:usize,d:crate::RetirementDemand)->bool{g>=d.copy_bytes}
}
pub mod opc {
 #[derive(Clone,Default)] pub struct OpcRelationship {pub id:String,pub rel_type:String,pub target:String,pub target_mode:u8} pub type Rel=OpcRelationship;
 #[derive(Clone,Default)] pub struct OpcRelationshipOwners(pub Vec<(String,Vec<Rel>)>);
 impl OpcRelationshipOwners {pub fn owner_count(&self)->usize{self.0.len()} pub fn groups(&self)->impl DoubleEndedIterator<Item=(&String,&Vec<Rel>)>+ExactSizeIterator{self.0.iter().map(|(k,v)|(k,v))}}
 pub mod diff {
  use super::Rel;
  pub struct Insert {pub index:usize,pub row:Rel} pub struct Remove {pub id:String,pub index:usize}
  pub struct Modify {pub id:String} pub struct Move {pub id:String,pub from:usize,pub to:usize}
  pub enum OpcRelationshipEdit<'a>{Insert(&'a Insert),Remove(&'a Remove),Modify(&'a Modify),Move(&'a Move)}
  pub enum Owned {Insert(Insert),Remove(Remove),Modify(Modify),Move(Move)}
  pub struct OpcDiff {pub owner:String,pub edit:Owned}
  impl OpcDiff {pub fn single_relationship_edit(&self)->Option<(&str,OpcRelationshipEdit<'_>)>{Some((&self.owner,match &self.edit{Owned::Insert(x)=>OpcRelationshipEdit::Insert(x),Owned::Remove(x)=>OpcRelationshipEdit::Remove(x),Owned::Modify(x)=>OpcRelationshipEdit::Modify(x),Owned::Move(x)=>OpcRelationshipEdit::Move(x)}))}}
 }
}
#[path=SOURCE] mod relationship_preflight;
mod relationship_growth { pub struct OpcRelationshipGrowth; impl OpcRelationshipGrowth {pub(crate) fn validates_rebind(&self,_:crate::relationship_preflight::OpcRelationshipIndexEdit,_:(usize,usize),_:(usize,usize),_:(u64,usize,usize,usize),_:(u64,usize,usize,usize),_:&crate::opc::OpcRelationshipOwners,_:&crate::RetainedAllocationEffect<'_>)->Result<bool,crate::ValueError>{Ok(false)}} }
#[path=POST] mod relationship_post;
use opc::diff::*; use opc::*; use relationship_preflight::*; use retained_clone::RetainedCloneRef;
fn main(){
 CASES
 for variant in 0..4{post_case(variant);}
}
fn case(owner:&str,groups:Vec<(&str,Vec<&str>)>,kind:&str,id:&str,index:usize,to:usize,expected:&str) {
 let expected_owner=groups.iter().position(|(key,_)|*key==owner);
 let base=OpcRelationshipOwners(groups.into_iter().map(|(o,ids)|(o.into(),ids.into_iter().map(|id|Rel{id:id.into(),..Default::default()}).collect())).collect());
 let edit=match kind{"insert"=>Owned::Insert(Insert{index,row:Rel{id:id.into(),..Default::default()}}),"remove"=>Owned::Remove(Remove{id:id.into(),index}),"modify"=>Owned::Modify(Modify{id:id.into()}),"move"=>Owned::Move(Move{id:id.into(),from:index,to}),_=>unreachable!()};
 let diff=OpcDiff{owner:owner.into(),edit};
 let d=RetainedCloneRef{data:&diff,id:(1,0,0,0)}; let b=RetainedCloneRef{data:&base,id:(2,0,0,0)};
 let mut e=RetainedAllocationEffect{grant:usize::MAX,remaining:100000,done:0,issuer:1,phantom:std::marker::PhantomData};
 let mut p=OpcRelationshipPreflight::begin(d,b,&mut e).result.unwrap().unwrap();
 let initial=e.done; e.remaining=0; p.advance(d,b,1,&mut e).result.unwrap(); assert_eq!(e.done,initial); assert!(!p.ready());
 let foreign_base=RetainedCloneRef{data:&base,id:(8,0,0,0)}; assert!(p.advance(d,foreign_base,1,&mut e).result.is_err());
 let mut foreign=RetainedAllocationEffect{grant:usize::MAX,remaining:100,done:0,issuer:2,phantom:std::marker::PhantomData};
 assert!(p.advance(d,b,1,&mut foreign).result.is_err());
 let foreign_diff=RetainedCloneRef{data:&diff,id:(9,0,0,0)}; assert!(p.advance(foreign_diff,b,1,&mut e).result.is_err());
 e=RetainedAllocationEffect{grant:usize::MAX,remaining:100000,done:0,issuer:1,phantom:std::marker::PhantomData};
 while !p.ready(){p.advance(d,b,1,&mut e).result.unwrap();}
 let result=p.authorized(d,b,&e);
 if expected=="invalid"{assert!(result.is_err());return}
 let got=result.unwrap().unwrap(); assert_eq!(Some(got.owner),expected_owner);
 let rendered=match got.edit {OpcRelationshipRowEdit::Insert(i)=>format!("insert:{i}"),OpcRelationshipRowEdit::Remove(i)=>format!("remove:{i}"),OpcRelationshipRowEdit::Modify(i)=>format!("modify:{i}"),OpcRelationshipRowEdit::Move{from,to}=>format!("move:{from}:{to}")};
 assert_eq!(rendered,expected);
}

fn post_case(variant:u8) {
 let base=OpcRelationshipOwners(vec![("sheet".into(),vec![Rel{id:"rId1".into(),rel_type:"type".into(),target:"path".into(),target_mode:0}])]);
 let mut post=base.clone();
 match variant { 1=>post.0[0].0="sheep".into(),2=>post.0[0].1[0].target="pats".into(),3=>post.0[0].1[0].target_mode=1,_=>() }
 let diff=OpcDiff{owner:"sheet".into(),edit:Owned::Modify(Modify{id:"rId1".into()})};
 let d=RetainedCloneRef{data:&diff,id:(1,0,0,0)}; let b=RetainedCloneRef{data:&base,id:(2,0,0,0)}; let p=RetainedCloneRef{data:&post,id:(3,0,0,0)};
 let mut e=RetainedAllocationEffect{grant:usize::MAX,remaining:10000,done:0,issuer:1,phantom:std::marker::PhantomData};
 let mut scan=OpcRelationshipPreflight::begin(d,b,&mut e).result.unwrap().unwrap();
 while !scan.ready(){scan.advance(d,b,1,&mut e).result.unwrap();}
 let mut state=None;
 e.remaining=0; relationship_post::OpcRelationshipPostCheck::advance(&mut state,&scan,d,b,p,1,&mut e).unwrap(); assert!(state.is_none());
 e.remaining=10000;
 relationship_post::OpcRelationshipPostCheck::advance(&mut state,&scan,d,b,p,1,&mut e).unwrap();
 let wrong=RetainedCloneRef{data:&post,id:(4,0,0,0)};
 assert!(relationship_post::OpcRelationshipPostCheck::advance(&mut state,&scan,d,b,wrong,1,&mut e).is_err());
 loop {
  match relationship_post::OpcRelationshipPostCheck::advance(&mut state,&scan,d,b,p,1,&mut e){
   Ok(RetainedCloneStep::Complete(_))=>{assert_eq!(variant,0);break},
   Ok(RetainedCloneStep::Progress(_))=>{},
   Err(_)=>{assert_ne!(variant,0);return}
  }
 }
 let check=state.unwrap(); assert!(check.check_candidate(&scan,d,b,&post,&e).is_ok());
 let foreign=post.clone(); assert!(check.check_candidate(&scan,d,b,&foreign,&e).is_err());
}

'''
def rs(s):
    return json.dumps(s, ensure_ascii=False)
cases=[]
for c in fixture:
    groups=','.join('('+rs(owner)+',vec!['+','.join(rs(i) for i in ids)+'])' for owner,ids in c['owners'])
    cases.append('case('+','.join([rs(c['owner']), 'vec!['+groups+']', rs(c['kind']), rs(c['id']), str(c.get('index') or 0), str(c.get('to') or 0), rs(c['expected'])])+');')
rust=rust.replace('SOURCE',rs(str(source))).replace('POST',rs(str(source.with_name('relationship-post.rs')))).replace(' CASES','\n'.join(cases))
path=generated/'relationship-preflight-law.rs'
path.write_text(rust)
binary=generated/'relationship-preflight-law'
subprocess.run(['rustc','--edition=2021','-Awarnings',str(path),'-o',str(binary)],check=True)
subprocess.run([str(binary)],check=True)
print('relationship preflight: shaped paid law and OpenPyXL XML round trips passed')
