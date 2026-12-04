"""🧪 Exercise actual relationship insertion, reverse and source-free close."""
from pathlib import Path
from openpyxl.packaging.relationship import Relationship, RelationshipList
from openpyxl.xml.functions import fromstring, tostring
for index in range(4):
    rows=[Relationship(Id=name,Type="type",Target="old") for name in ("A","B","C")]
    rows.insert(index,Relationship(Id="N",Type="urn:ü/type",Target="π/new",TargetMode="External"))
    decoded=RelationshipList.from_tree(fromstring(tostring(RelationshipList(rows).to_tree())))
    expected=["A","B","C"];expected.insert(index,"N")
    assert [row.Id for row in decoded]==expected and decoded[index].Target=="π/new" and decoded[index].TargetMode=="External"
fixture=Path(__file__).with_name('audit-zip-relationship-authored.py')
s=fixture.read_text()
marker='s+=extra\nrs=lambda x:'
assert s.count(marker)==1
extra=r'''
s=s.replace('impl OpcRelationshipOwners {','impl OpcRelationshipOwners {pub fn group_at_mut(&mut self,index:usize)->Option<(&str,&mut Vec<OpcRelationship>)>{self.0.get_mut(index).map(|(owner,rows)|(owner.as_str(),rows))}')
s+='\n#[path='+json.dumps(str(source.with_name('relationship-insert.rs')),ensure_ascii=False)+'] mod relationship_insert;\n'
s=s.replace('for variant in 0..9{authored_case(variant);}', 'for variant in 0..9{authored_case(variant);} for index in 0..=3{for cut in 0..8{for close in [false,true]{insert_case(index,cut,close);}}}')
s+=r"""
fn insert_case(index:usize,cut:usize,close:bool){
 let base=OpcRelationshipOwners(vec![("owner".into(),["A","B","C"].into_iter().map(|id|Rel{id:id.into(),rel_type:"type".into(),target:"old".into(),target_mode:OpcTargetMode::Internal}).collect())]);
 let diff=OpcDiff{owner:"owner".into(),edit:Owned::Insert(Insert{index,row:Rel{id:"N".into(),rel_type:"urn:ü/type".into(),target:"π/new".into(),target_mode:OpcTargetMode::External}})};let d=RetainedCloneRef{data:&diff,id:(11,0,0,0)};let b=RetainedCloneRef{data:&base,id:(22,0,0,0)};
 let mut proof=OpcRelationshipPreflight::begin(d,b,&mut fx(usize::MAX,1,1)).result.unwrap().unwrap();while !proof.ready(){proof.advance(d,b,128,&mut fx(usize::MAX,129,1)).result.unwrap();}
 let(_,w)=relationship_authored::authored_relationship_quote::<OpcDiff>().unwrap();let(src,_)=relationship_authored::project_authored_relationship(&proof,d,b,&mut fx(usize::MAX,w,1)).result.unwrap().unwrap();let mut draft=None;relationship_authored::OpcRelationshipRowDraft::receive(&src,&mut draft,&mut fx(usize::MAX,1,1)).unwrap();while !draft.as_ref().unwrap().ready(){draft.as_mut().unwrap().advance(&src,&mut fx(usize::MAX,1,1)).unwrap();}let mut staged=None;relationship_authored::OpcRelationshipRowDraft::take(&mut draft,&src,&mut staged,&mut fx(usize::MAX,1,1)).unwrap();
 let mut post=base.clone();post.0[0].1.reserve(1);let originals:Vec<_>=post.0[0].1.iter().map(|r|(r.id.clone(),r.id.as_ptr(),r.rel_type.as_ptr(),r.target.as_ptr())).collect();let p=RetainedCloneRef{data:&post,id:(33,0,0,0)};let mut check=None;loop{let(_,w)=relationship_post::OpcRelationshipPostCheck::quote(128);if matches!(relationship_post::OpcRelationshipPostCheck::advance(&mut check,&proof,d,b,p,128,&mut fx(usize::MAX,w,1)).unwrap(),RetainedCloneStep::Complete(_)){break}}
 let mut owner=None;let foreign=post.clone();assert!(relationship_insert::OpcRelationshipInsert::begin(check.as_ref().unwrap(),&proof,d,b,&src,&foreign,&mut staged,&mut owner,&mut fx(usize::MAX,1,1)).is_err());let mut denied=fx(0,1,1);relationship_insert::OpcRelationshipInsert::begin(check.as_ref().unwrap(),&proof,d,b,&src,&post,&mut staged,&mut owner,&mut denied).unwrap();assert!(staged.is_some()&&owner.is_none()&&denied.done==0);relationship_insert::OpcRelationshipInsert::begin(check.as_ref().unwrap(),&proof,d,b,&src,&post,&mut staged,&mut owner,&mut fx(usize::MAX,1,1)).unwrap();assert!(staged.is_none());let own=owner.as_mut().unwrap();assert!(own.advance(&mut post,false,&mut fx(usize::MAX,2,2)).is_err());let mut foreign=post.clone();assert!(own.advance(&mut foreign,false,&mut fx(usize::MAX,2,1)).is_err());
 assert!(own.check_applied(&post,&fx(usize::MAX,1,1)).is_err());let mut finals=0;for _ in 0..cut{if own.complete(){break}if own.final_step(){finals+=1}let mut denied=fx(usize::MAX,0,1);own.advance(&mut post,false,&mut denied).unwrap();assert_eq!(denied.done,0);own.advance(&mut post,false,&mut fx(usize::MAX,2,1)).unwrap();}
 if own.complete(){assert!(own.check_applied(&post,&fx(usize::MAX,1,1)).is_ok());assert!(own.check_applied(&post,&fx(usize::MAX,1,2)).is_err());assert!(own.check_applied(&post.clone(),&fx(usize::MAX,1,1)).is_err());post.0[0].1[index].target_mode=OpcTargetMode::Internal;assert!(own.check_applied(&post,&fx(usize::MAX,1,1)).is_err());post.0[0].1[index].target_mode=OpcTargetMode::External;assert_eq!(finals,1);assert_eq!(post.0[0].1[index].id,"N");assert_eq!(post.0[0].1[index].target,"π/new");assert_eq!(post.0[0].1[index].target_mode,OpcTargetMode::External);let mut expected=vec!["A","B","C"];expected.insert(index,"N");assert_eq!(post.0[0].1.iter().map(|r|r.id.as_str()).collect::<Vec<_>>(),expected);}
 if !close{while !own.restored(){own.advance(&mut post,true,&mut fx(usize::MAX,2,1)).unwrap();}assert_eq!(post.0[0].1.len(),originals.len());for (row,(id,a,b,c)) in post.0[0].1.iter().zip(&originals){assert_eq!(&row.id,id);assert_eq!((row.id.as_ptr(),row.rel_type.as_ptr(),row.target.as_ptr()),(*a,*b,*c));}}
 assert!(own.release(&mut fx(usize::MAX,1,2)).is_err());let(d,w)=own.release_demand().unwrap();if w>0{let mut denied=fx(0,w,1);own.release(&mut denied).unwrap();assert_eq!(denied.done,0);let step=own.release(&mut fx(usize::MAX,w,1)).unwrap();match step{RetainedCloneStep::Complete(mark)=>assert_eq!(mark.released_bytes,d.release_bytes),_=>panic!("held row release pending")}}else{assert!(matches!(own.release(&mut fx(usize::MAX,0,1)).unwrap(),RetainedCloneStep::Complete(_)));}drop(owner.take());
}
"""
'''
s=s.replace(marker,'s+=extra\n'+extra+'\nrs=lambda x:')
exec(compile(s,str(fixture),'exec'),{'__file__':str(fixture),'__name__':'__main__'})
