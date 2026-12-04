"""🧪 Exercise actual source-bound relationship projection and paid staging."""
from pathlib import Path
import json, subprocess
from openpyxl.packaging.relationship import Relationship
from openpyxl.xml.functions import fromstring, tostring
T=Path(__file__).parent
cases=json.loads((T/'zip-relationship-authored-cases.json').read_text())
assert len(cases)==9
assert cases[0]['kind']=='insert' and set(cases[0]['authored'])=={'type','target','mode'}
for flags, case in enumerate(cases[1:]):
 assert case['kind']=='modify'
 assert set(case['authored'])==({key for bit,key in ((1,'type'),(2,'target'),(4,'mode')) if flags&bit})
for case in cases:
 authored=case['authored']
 attrs={'Id':case['id'],'Type':authored.get('type','urn:old'),'Target':authored.get('target','old-target')}
 if 'mode' in authored: attrs['TargetMode']=authored['mode']
 roundtrip=Relationship.from_tree(fromstring(tostring(Relationship(**attrs).to_tree())))
 assert (roundtrip.Id,roundtrip.Type,roundtrip.Target,roundtrip.TargetMode)==(attrs['Id'],attrs['Type'],attrs['Target'],attrs.get('TargetMode'))

p=T/"audit-zip-relationship-preflight.py"
scope={"__file__":str(p)}
exec(compile(p.read_text().split("def rs(s):",1)[0],str(p),"exec"),scope)
s=scope["rust"]
s=s.replace("fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}","fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self} fn retained_progress(&self)->RetainedCloneProgress{Default::default()}")
s=s.replace("struct RetirementDemand { copy_bytes:usize, depth:usize }","struct RetirementDemand { copy_bytes:usize, capacity_bytes:usize, release_bytes:usize, depth:usize }")
s=s.replace("struct RetainedCloneProgress { copied_items:usize, copied_bytes:usize }","struct RetainedCloneProgress { copied_items:usize, copied_bytes:usize, retained_capacity_bytes:usize, released_bytes:usize }")
s=s.replace("pub enum RetainedCloneStep", "impl RetainedCloneProgress{fn saturating_add(self,o:Self)->Self{Self{copied_items:self.copied_items+o.copied_items,copied_bytes:self.copied_bytes+o.copied_bytes,retained_capacity_bytes:self.retained_capacity_bytes+o.retained_capacity_bytes,released_bytes:self.released_bytes+o.released_bytes}}}\n#[derive(Clone,Copy)] pub struct Grant{maximum_copy_bytes:usize,maximum_capacity_bytes:usize,maximum_release_bytes:usize}\npub enum RetainedCloneStep")
s=s.replace("{ grant:usize, remaining:u64, done:u128, issuer:u64, phantom:","{ actual:Option<usize>, grant:usize, remaining:u64, done:u128, issuer:u64, phantom:")
s=s.replace("RetainedAllocationEffect{grant:","RetainedAllocationEffect{actual:None,grant:")
s=s.replace("fn grant(&self)->usize{self.grant}","fn grant(&self)->Grant{Grant{maximum_copy_bytes:self.grant,maximum_capacity_bytes:self.grant,maximum_release_bytes:self.grant}} fn actual(&mut self)->&mut Option<usize>{&mut self.actual}")
s=s.replace("pub fn retained_clone_grant_admits(g:usize,d:crate::RetirementDemand)->bool{g>=d.copy_bytes}","pub fn retained_clone_grant_admits(g:crate::Grant,d:crate::RetirementDemand)->bool{g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes}")
old="impl<'a,T> RetainedCloneRef<'a,T>{pub fn get(self)->&'a T{self.data} pub fn reference_identity(self)->(u64,usize,usize,usize){self.id}}"
new="""impl<'a,T> RetainedCloneRef<'a,T>{pub fn projection_demand<U>()->crate::RetirementDemand{crate::RetirementDemand{copy_bytes:8,depth:1,..Default::default()}}pub fn projection_work_demand(n:u64)->Result<u64,crate::ValueError>{Ok(n+5)}pub fn project_paid<U>(self,field:usize,n:u64,w:u64,_:crate::Grant,f:impl FnOnce(&'a T)->crate::RetainedWorkOutcome<&'a U>)->crate::RetainedWorkOutcome<Option<(RetainedCloneRef<'a,U>,crate::RetainedCloneProgress)>>{let r=f(self.data);crate::RetainedWorkOutcome{result:r.result.map(|data|Some((RetainedCloneRef{data,id:(self.id.0,self.id.1,field,n as usize)},crate::RetainedCloneProgress{copied_items:1,copied_bytes:8,..Default::default()}))),work:if r.work==n as u128{w as u128}else{0}}}pub fn get(self)->&'a T{self.data}pub fn reference_identity(self)->(u64,usize,usize,usize){self.id}}"""
assert old in s;s=s.replace(old,new)
s=s.replace("pub struct OpcRelationship {pub id:String,pub rel_type:String,pub target:String,pub target_mode:u8}","pub struct OpcRelationship {pub id:String,pub rel_type:String,pub target:String,pub target_mode:OpcTargetMode}")
s=s.replace(" #[derive(Clone,Default)] pub struct OpcRelationship", " #[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub enum OpcTargetMode{#[default] Internal,External}\n #[derive(Clone,Default)] pub struct OpcRelationship",1)
s=s.replace("pub struct Modify {pub id:String}","#[derive(Default)] pub struct Patch{pub rel_type:Option<String>,pub target:Option<String>,pub target_mode:Option<super::OpcTargetMode>} pub struct Modify {pub id:String,pub patch:Patch}")
s=s.replace("Modify{id:id.into()}","Modify{id:id.into(),patch:Patch::default()}")
s=s.replace("target_mode:0}","target_mode:OpcTargetMode::Internal}").replace("target_mode=1", "target_mode=OpcTargetMode::External").replace("Modify{id:\"rId1\".into()}","Modify{id:\"rId1\".into(),patch:Patch::default()}")
source=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/📦️opc/🔺️diff/🧳️retained/relationship-authored.rs').resolve()
s=s.replace("#[path=POST] mod relationship_post;", "#[path=POST] mod relationship_post;\n#[path="+json.dumps(str(source),ensure_ascii=False)+"] mod relationship_authored;")
s=s.replace(" for variant in 0..4{post_case(variant);}"," for variant in 0..4{post_case(variant);} for variant in 0..9{authored_case(variant);}")
extra=r"""
fn fx(grant:usize,work:u64,issuer:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{actual:None,grant,remaining:work,done:0,issuer,phantom:std::marker::PhantomData}}
fn authored_case(variant:u8){
 let insert=variant==0;let flags=variant.saturating_sub(1);let id="rId漢".to_string();let ty="urn:ü/type".to_string();let target="π/target".to_string();
 let base=OpcRelationshipOwners(vec![("owner".into(),if insert{vec![]}else{vec![Rel{id:id.clone(),..Default::default()}]})]);
 let mode=if insert||flags&4!=0{Some(OpcTargetMode::External)}else{None};
 let edit=if insert{Owned::Insert(Insert{index:0,row:Rel{id:id.clone(),rel_type:ty.clone(),target:target.clone(),target_mode:mode.unwrap()}})}else{Owned::Modify(Modify{id:id.clone(),patch:Patch{rel_type:(flags&1!=0).then(||ty.clone()),target:(flags&2!=0).then(||target.clone()),target_mode:mode}})};
 let diff=OpcDiff{owner:"owner".into(),edit};let d=RetainedCloneRef{data:&diff,id:(11,0,0,0)};let b=RetainedCloneRef{data:&base,id:(22,0,0,0)};let mut proof=OpcRelationshipPreflight::begin(d,b,&mut fx(usize::MAX,1,1)).result.unwrap().unwrap();while !proof.ready(){proof.advance(d,b,128,&mut fx(usize::MAX,129,1)).result.unwrap();}
 let(q,w)=relationship_authored::authored_relationship_quote::<OpcDiff>().unwrap();assert!(relationship_authored::project_authored_relationship(&proof,d,b,&mut fx(0,w,1)).result.unwrap().is_none());assert!(relationship_authored::project_authored_relationship(&proof,d,b,&mut fx(usize::MAX,w,2)).result.is_err());let bad=RetainedCloneRef{data:&base,id:(23,0,0,0)};assert!(relationship_authored::project_authored_relationship(&proof,d,bad,&mut fx(usize::MAX,w,1)).result.is_err());
 let(src,_)=relationship_authored::project_authored_relationship(&proof,d,b,&mut fx(usize::MAX,w,1)).result.unwrap().unwrap();assert_eq!(src.id().get(),&id);assert_eq!(src.rel_type().is_some(),insert||flags&1!=0);assert_eq!(src.target().is_some(),insert||flags&2!=0);assert_eq!(src.target_mode(),mode);
 for cut in 0..40{let mut draft=None;relationship_authored::OpcRelationshipRowDraft::receive(&src,&mut draft,&mut fx(usize::MAX,1,1)).unwrap();for _ in 0..cut{if draft.as_ref().unwrap().ready(){break}let mut zero=fx(0,1,1);draft.as_mut().unwrap().advance(&src,&mut zero).unwrap();assert_eq!(zero.done,0);draft.as_mut().unwrap().advance(&src,&mut fx(usize::MAX,1,1)).unwrap();}assert!(draft.as_mut().unwrap().advance(&src,&mut fx(usize::MAX,1,2)).is_err());while draft.is_some(){relationship_authored::OpcRelationshipRowDraft::close(&mut draft,&mut fx(usize::MAX,1,1)).unwrap();}}
 let mut draft=None;relationship_authored::OpcRelationshipRowDraft::receive(&src,&mut draft,&mut fx(usize::MAX,1,1)).unwrap();while !draft.as_ref().unwrap().ready(){draft.as_mut().unwrap().advance(&src,&mut fx(usize::MAX,1,1)).unwrap();}let mut staged=None;relationship_authored::OpcRelationshipRowDraft::take(&mut draft,&src,&mut staged,&mut fx(usize::MAX,1,1)).unwrap();assert_eq!(staged.as_ref().unwrap().location(),src.edit());let mut output=None;assert!(relationship_authored::OpcStagedRelationshipRow::take(&mut staged,&mut output,&mut fx(usize::MAX,1,2)).is_err());relationship_authored::OpcStagedRelationshipRow::take(&mut staged,&mut output,&mut fx(usize::MAX,1,1)).unwrap();let row=output.unwrap();assert_eq!(row.id,insert.then(||id.clone()));assert_eq!(row.rel_type,(insert||flags&1!=0).then(||ty.clone()));assert_eq!(row.target,(insert||flags&2!=0).then(||target.clone()));assert_eq!(row.target_mode,mode);assert!(q.copy_bytes>0);
 let mut draft=None;relationship_authored::OpcRelationshipRowDraft::receive(&src,&mut draft,&mut fx(usize::MAX,1,1)).unwrap();while !draft.as_ref().unwrap().ready(){draft.as_mut().unwrap().advance(&src,&mut fx(usize::MAX,1,1)).unwrap();}let mut staged=None;relationship_authored::OpcRelationshipRowDraft::take(&mut draft,&src,&mut staged,&mut fx(usize::MAX,1,1)).unwrap();let demand=staged.as_ref().unwrap().close_quote().unwrap();assert!(relationship_authored::OpcStagedRelationshipRow::close(&mut staged,&mut fx(usize::MAX,1,2)).is_err());let mut denied=fx(0,1,1);relationship_authored::OpcStagedRelationshipRow::close(&mut staged,&mut denied).unwrap();assert!(staged.is_some()&&denied.done==0);let closed=relationship_authored::OpcStagedRelationshipRow::close(&mut staged,&mut fx(usize::MAX,1,1)).unwrap();match closed{RetainedCloneStep::Complete(mark)=>assert_eq!(mark.released_bytes,demand.release_bytes),_=>panic!("staged close pending")};assert!(staged.is_none());
}
"""
s+=extra
rs=lambda x:json.dumps(x,ensure_ascii=False)
cases=[]
for c in scope['fixture']:
 groups=','.join('('+rs(owner)+',vec!['+','.join(rs(i) for i in ids)+'])' for owner,ids in c['owners'])
 cases.append('case('+','.join([rs(c['owner']), 'vec!['+groups+']', rs(c['kind']), rs(c['id']), str(c.get('index') or 0), str(c.get('to') or 0), rs(c['expected'])])+');')
s=s.replace('SOURCE',rs(str(scope['source']))).replace('POST',rs(str(scope['source'].with_name('relationship-post.rs')))).replace(' CASES','\n'.join(cases))
d=scope['generated']; f=d/'relationship-authored-law.rs'; exe=d/'relationship-authored-law';f.write_text(s)
subprocess.run(['rustc','--edition=2021','-Awarnings',str(f),'-o',str(exe)],check=True);subprocess.run([str(exe)],check=True)
print('actual relationship authored projection and paid staging: insert, sparse modifications, cuts and issuer denial passed')
