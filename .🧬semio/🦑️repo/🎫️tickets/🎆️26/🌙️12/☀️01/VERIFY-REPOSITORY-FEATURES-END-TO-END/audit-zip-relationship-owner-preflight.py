"""🧪 Exercise actual owner rank proof with neutral ordering and OPC XML round trips."""
from pathlib import Path
import ast,json,subprocess
from openpyxl.packaging.relationship import Relationship, RelationshipList
from openpyxl.xml.functions import fromstring,tostring
ticket=Path(__file__).parent
fixture=json.loads((ticket/'zip-relationship-owner-preflight.json').read_text())
for c in fixture:
 for _,ids in c['owners']:
  xml=RelationshipList([Relationship(Id=i,Type='urn:t',Target='x') for i in ids])
  assert [r.Id for r in RelationshipList.from_tree(fromstring(tostring(xml.to_tree())))]==ids
 if c['expected']!='invalid':
  keys=[k for k,_ in c['owners']]
  assert keys==sorted(keys,key=lambda x:x.encode())
  if c['kind']=='insert':assert sum(k.encode()<c['owner'].encode() for k in keys)==c['index']
p=ticket/'audit-zip-relationship-preflight.py';tree=ast.parse(p.read_text());s=next(ast.literal_eval(n.value) for n in tree.body if isinstance(n,ast.Assign) and any(isinstance(t,ast.Name) and t.id=='rust' for t in n.targets))
s=s.replace('pub struct OpcDiff {pub owner:String,pub edit:Owned}', 'pub struct OpcDiff {pub owner:String,pub edit:Owned,pub structural:Option<OwnerOwned>}')
s=s.replace('impl OpcDiff {pub fn single_relationship_edit', '''pub struct OwnerRow{pub owner:String,pub relationships:Vec<Rel>} pub struct OwnerInsert{pub row:OwnerRow,pub index:usize} pub struct OwnerRemove{pub id:String,pub index:usize}
  pub enum OwnerOwned{Insert(OwnerInsert),Remove(OwnerRemove)} pub enum OpcRelationshipOwnerEdit<'a>{Insert(&'a OwnerInsert),Remove(&'a OwnerRemove)}
  impl OpcDiff {pub fn single_relationship_owner_edit(&self)->Option<OpcRelationshipOwnerEdit<'_>>{match &self.structural{Some(OwnerOwned::Insert(x))=>Some(OpcRelationshipOwnerEdit::Insert(x)),Some(OwnerOwned::Remove(x))=>Some(OpcRelationshipOwnerEdit::Remove(x)),None=>None}}}
  impl OpcDiff {pub fn single_relationship_edit''')
s=s.replace('OpcDiff{owner:owner.into(),edit}', 'OpcDiff{owner:owner.into(),edit,structural:None}').replace('OpcDiff{owner:"sheet".into(),edit:Owned::Modify(Modify{id:"rId1".into()})}', 'OpcDiff{owner:"sheet".into(),edit:Owned::Modify(Modify{id:"rId1".into()}),structural:None}')
s=s.replace(' CASES\n for variant in 0..4{post_case(variant);}', ' OWNER_CASES')
s+=r"""
#[path=OWNER] mod relationship_owner_preflight;
fn owner_case(owner:&str,groups:Vec<(&str,Vec<&str>)>,kind:&str,index:usize,ids:Vec<&str>,expected:&str) {
 let base=OpcRelationshipOwners(groups.into_iter().map(|(k,ids)|(k.into(),ids.into_iter().map(|id|Rel{id:id.into(),..Default::default()}).collect())).collect());
 let structural=if kind=="insert"{OwnerOwned::Insert(OwnerInsert{index,row:OwnerRow{owner:owner.into(),relationships:ids.into_iter().map(|id|Rel{id:id.into(),..Default::default()}).collect()}})}else{OwnerOwned::Remove(OwnerRemove{id:owner.into(),index})};
 let diff=OpcDiff{owner:String::new(),edit:Owned::Modify(Modify{id:String::new()}),structural:Some(structural)};
 let d=RetainedCloneRef{data:&diff,id:(1,0,0,0)};let b=RetainedCloneRef{data:&base,id:(2,0,0,0)};
 let mut e=RetainedAllocationEffect{grant:usize::MAX,remaining:100000,done:0,issuer:1,phantom:std::marker::PhantomData};
 let mut proof=relationship_owner_preflight::OpcRelationshipOwnerPreflight::begin(d,b,&mut e).result.unwrap().unwrap();
 e.remaining=0;let start=e.done;proof.advance(d,b,1,&mut e).result.unwrap();assert_eq!(e.done,start);assert!(!proof.ready());
 let mut foreign=RetainedAllocationEffect{grant:usize::MAX,remaining:10,done:0,issuer:2,phantom:std::marker::PhantomData};assert!(proof.advance(d,b,1,&mut foreign).result.is_err());
 let wrong=RetainedCloneRef{data:&base,id:(8,0,0,0)};assert!(proof.advance(d,wrong,1,&mut e).result.is_err());e.remaining=100000;
 while !proof.ready(){proof.advance(d,b,1,&mut e).result.unwrap();}
 let result=proof.authorized(d,b,&e);
 if expected=="invalid"{assert!(result.is_err());return}
 let got=result.unwrap().unwrap();let value=match got{relationship_owner_preflight::OpcRelationshipOwnerIndexEdit::Insert(i)=>format!("insert:{i}"),relationship_owner_preflight::OpcRelationshipOwnerIndexEdit::Remove(i)=>format!("remove:{i}")};
 assert_eq!(value,expected)
}
"""
rs=lambda x:json.dumps(x,ensure_ascii=False)
cases=[]
for c in fixture:
 groups=','.join('('+rs(k)+',vec!['+','.join(rs(i) for i in ids)+'])' for k,ids in c['owners'])
 cases.append('owner_case('+','.join([rs(c['owner']),'vec!['+groups+']',rs(c['kind']),str(c['index']),'vec!['+','.join(rs(i) for i in c.get('ids',[]))+']',rs(c['expected'])])+');')
root=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/📦️opc/🔺️diff/🧳️retained').resolve()
s=s.replace(' OWNER_CASES','\n'.join(cases))
for k,p in [('OWNER',root.parent/'🧳️owner-retained'/'relationship-owner-preflight.rs'),('SOURCE',root/'relationship-preflight.rs'),('POST',root/'relationship-post.rs')]:s=s.replace(k,rs(str(p)))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True);path=generated/'relationship-owner-preflight-law.rs';path.write_text(s);exe=generated/'relationship-owner-preflight-law'
subprocess.run(['rustc','--edition=2021','-Awarnings',str(path),'-o',str(exe)],check=True);subprocess.run([str(exe)],check=True)
print('relationship owner preflight: ordered ranks, unique IDs, bounded turns and OpenPyXL XML passed')
