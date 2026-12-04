"""🧪 Exercise actual retained relationship move and removal across paid interruption cuts."""
from pathlib import Path
import ast
import json
import subprocess

ticket=Path(__file__).parent
tree=ast.parse((ticket/'audit-zip-relationship-preflight.py').read_text())
rust=next(ast.literal_eval(n.value) for n in tree.body if isinstance(n,ast.Assign) and any(isinstance(t,ast.Name) and t.id=='rust' for t in n.targets))
root=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/📦️opc/🔺️diff/🧳️retained').resolve()
rust=rust.replace('SOURCE',json.dumps(str(root/'relationship-preflight.rs'),ensure_ascii=False))
rust=rust.replace('POST',json.dumps(str(root/'relationship-post.rs'),ensure_ascii=False))
rust=rust.replace('#[path=POST]', '#[path=POST]')
rust=rust.replace('copy_bytes:usize, depth:usize }','copy_bytes:usize, depth:usize, release_bytes:usize }')
rust=rust.replace('copied_items:usize, copied_bytes:usize }','copied_items:usize, copied_bytes:usize, released_bytes:usize }')
rust=rust.replace('g>=d.copy_bytes','g>=d.copy_bytes && g>=d.release_bytes')
rust=rust.replace('pub fn owner_count(&self)->usize{self.0.len()}', 'pub fn group_at_mut(&mut self,i:usize)->Option<(&str,&mut Vec<Rel>)>{self.0.get_mut(i).map(|(k,v)|(k.as_str(),v))} pub fn owner_count(&self)->usize{self.0.len()}')
rust=rust.replace('fn main(){\n CASES\n for variant in 0..4{post_case(variant);}\n}', 'fn main(){ for cut in 0..5 { physical_case(false,cut); physical_case(true,cut); } physical_move(); physical_release(); }')
rust += r'''
#[path=PHYSICAL] mod relationship_physical;
use relationship_physical::OpcRelationshipPhysicalEdit;
fn fixture(remove:bool)->(OpcDiff,OpcRelationshipOwners,OpcRelationshipOwners) {
 let base=OpcRelationshipOwners(vec![("sheet".into(),(0..4).map(|i|Rel{id:format!("rId{i}"),rel_type:format!("type{i}"),target:format!("path{i}"),target_mode:0}).collect())]);
 let post=base.clone();
 let edit=if remove{Owned::Remove(Remove{id:"rId0".into(),index:0})}else{Owned::Move(Move{id:"rId0".into(),from:0,to:3})};
 (OpcDiff{owner:"sheet".into(),edit},base,post)
}
fn effect()->RetainedAllocationEffect<'static>{RetainedAllocationEffect{grant:usize::MAX,remaining:100000,done:0,issuer:1,phantom:std::marker::PhantomData}}
fn owner(diff:&OpcDiff,base:&OpcRelationshipOwners,post:&OpcRelationshipOwners,e:&mut RetainedAllocationEffect<'_>)->OpcRelationshipPhysicalEdit {
 let d=RetainedCloneRef{data:diff,id:(1,0,0,0)}; let b=RetainedCloneRef{data:base,id:(2,0,0,0)}; let p=RetainedCloneRef{data:post,id:(3,0,0,0)};
 let mut scan=OpcRelationshipPreflight::begin(d,b,e).result.unwrap().unwrap();
 while !scan.ready(){scan.advance(d,b,1,e).result.unwrap();}
 let mut verifier=None;
 loop {if matches!(relationship_post::OpcRelationshipPostCheck::advance(&mut verifier,&scan,d,b,p,1,e).unwrap(),RetainedCloneStep::Complete(_)){break}}
 OpcRelationshipPhysicalEdit::begin(&scan,verifier.as_ref().unwrap(),d,b,post,e).result.unwrap().unwrap()
}
fn ids(post:&OpcRelationshipOwners)->Vec<(usize,usize,usize)>{post.0[0].1.iter().map(|r|(r.id.as_ptr() as usize,r.rel_type.as_ptr() as usize,r.target.as_ptr() as usize)).collect()}
fn physical_case(remove:bool,cut:usize){
 let (d,b,mut post)=fixture(remove); let mut e=effect(); let mut v=owner(&d,&b,&post,&mut e);
 let before=ids(&post);let backing=post.0[0].1.as_ptr() as usize;
 let mut foreign=effect();foreign.issuer=2;
 assert!(v.advance(&mut post,false,&mut foreign).result.is_err());
 e.remaining=0;let previous=ids(&post);v.advance(&mut post,false,&mut e).result.unwrap();assert_eq!(previous,ids(&post));e.remaining=100000;
 for _ in 0..cut {if v.complete(){break} v.advance(&mut post,false,&mut e).result.unwrap();}
 while !matches!(v.advance(&mut post,true,&mut e).result.unwrap(),RetainedCloneStep::Complete(_)){}
 assert_eq!(before,ids(&post));assert_eq!(backing,post.0[0].1.as_ptr() as usize);
}
fn physical_move(){
 let(d,b,mut post)=fixture(false);let mut e=effect();let mut v=owner(&d,&b,&post,&mut e);
 let before=ids(&post);let backing=post.0[0].1.as_ptr() as usize;let mut final_count=0;
 while !v.complete(){if v.final_write(){final_count+=1} v.advance(&mut post,false,&mut e).result.unwrap();}
 assert_eq!(final_count,1);v.check_applied(&post,&e).unwrap();
 assert_eq!(ids(&post),vec![before[1],before[2],before[3],before[0]]);assert_eq!(post.0[0].1.as_ptr() as usize,backing);
 let foreign=post.clone();assert!(v.check_applied(&foreign,&e).is_err());
}
fn physical_release(){
 let(d,b,mut post)=fixture(true);let mut e=effect();let mut v=owner(&d,&b,&post,&mut e);
 let before=ids(&post);let backing=post.0[0].1.as_ptr() as usize;let mut final_count=0;
 while !v.complete(){if v.final_write(){final_count+=1} v.advance(&mut post,false,&mut e).result.unwrap();}
 assert_eq!(final_count,1);assert!(v.applied());v.check_applied(&post,&e).unwrap();
 assert_eq!(ids(&post),before[1..]);assert_eq!(post.0[0].1.as_ptr() as usize,backing);
 let demand=v.release_demand().unwrap().unwrap();assert!(demand.release_bytes>0);
 let mut foreign=effect();foreign.issuer=2;assert!(v.release(&mut foreign).is_err());
 e.grant=0;v.release(&mut e).unwrap();assert!(v.displaced().is_some());e.grant=usize::MAX;
 v.release(&mut e).unwrap();assert!(v.displaced().is_none());
}
'''
rust=rust.replace('PHYSICAL',json.dumps(str(root/'relationship-physical.rs'),ensure_ascii=False))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
path=generated/'relationship-physical-law.rs';path.write_text(rust)
binary=generated/'relationship-physical-law'
subprocess.run(['rustc','--edition=2021','-Awarnings',str(path),'-o',str(binary)],check=True)
subprocess.run([str(binary)],check=True)
print('relationship physical move/remove interruption and release law passed')
