"""🧪 Compare real sweep source and staged per-edge traversal with typed rectangles."""
from pathlib import Path
import os
import json
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
repo = Path.cwd()
source = next(repo.glob("✏️s/**/📕️xlsx/**/🗣️vocabulary/📏️overlap/🦀️.rs")).read_text()
original = source[source.index("use std::cmp"):source.index("#[cfg(test)]")]
probe = r'''
pub fn next_left(s:&ArrayOverlapSweep)->Option<usize>{s.walk.or(s.pending).and_then(|i|s.nodes[i].left)}
pub fn walk(s:&ArrayOverlapSweep)->Option<usize>{s.walk}
pub fn pending(s:&ArrayOverlapSweep)->Option<usize>{s.pending}
pub fn state(s:&ArrayOverlapSweep)->(Option<usize>,Option<usize>,Option<usize>){(s.selected,s.search,s.predecessor)}
pub fn choice(s:&ArrayOverlapSweep)->Option<(usize,Option<usize>,Option<usize>)>{
 let i=s.selected?;let j=s.search?;let pred=if s.nodes[j].bounds[1]<=s.nodes[i].bounds[3]{Some(j)}else{s.predecessor};
 let next=if s.nodes[j].bounds[1]<=s.nodes[i].bounds[3]{s.nodes[j].right}else{s.nodes[j].left};
 Some((i,next,pred))
}
pub fn selected_bounds(s:&ArrayOverlapSweep)->[u32;4]{s.nodes[s.selected.unwrap()].bounds}
pub fn buffer(s:&ArrayOverlapSweep)->*const (){s.nodes.as_ptr().cast()}
pub fn expiry(s:&ArrayOverlapSweep)->(Option<usize>,Option<usize>,Option<usize>){(s.expired,s.sift,s.active)}
pub fn heap(s:&ArrayOverlapSweep)->Vec<(u32,usize)>{s.expires.iter().map(|Reverse(x)|*x).collect()}
pub fn pending_bounds(s:&ArrayOverlapSweep)->[u32;4]{s.nodes[s.pending.unwrap()].bounds}
pub fn expected_category(s:&ArrayOverlapSweep)->Option<usize>{
 if s.overlapping{return None}
 if s.expired.is_some(){return Some(if s.sift.is_some(){2}else{3})}
 if s.selected.is_some(){return Some(if s.search.is_some(){1}else{5})}
 let i=s.walk.or(s.pending)?;Some(if s.nodes[i].left.is_some(){0}else{4})
}
pub fn expected_sift(s:&ArrayOverlapSweep)->(Option<usize>,Vec<(u32,usize)>){
 let mut heap=s.expires.clone();let j=s.sift.unwrap();let left=2*j+1;
 let next=if left<heap.len(){let right=left+1;let child=if right<heap.len()&&heap[right]>heap[left]{right}else{left};if heap[j]<heap[child]{heap.swap(j,child);Some(child)}else{None}}else{None};
 (next,heap.iter().map(|Reverse(x)|*x).collect())
}

'''
cases=json.loads((ticket/"xlsx-rectangle-overlap-cases.json").read_text())
fixture=",\n".join(f"([{','.join(map(str,c['target']))}], vec![{','.join('['+','.join(map(str,r))+']' for r in c['candidates'])}], {str(c['overlap']).lower()})" for c in cases)
law = r'''
fn feed_old(s:&mut old::ArrayOverlapSweep,b:[u32;4])->bool {
 while let Some(d)=s.next_storage() {let q=s.storage_demand(d);let a=s.reserve(d).unwrap();assert_eq!(q.copy_bytes,a.copy_bytes);assert_eq!(q.release_bytes,a.release_bytes);assert!(a.capacity_bytes>=q.capacity_bytes);}
 s.record(b).unwrap()
}
fn feed_new(s:&mut staged::ArrayOverlapSweep,b:[u32;4])->bool {
 while let Some(d)=s.next_storage() {let q=s.storage_demand(d);let a=s.reserve(d).unwrap();assert_eq!(q.copy_bytes,a.copy_bytes);assert_eq!(q.release_bytes,a.release_bytes);assert!(a.capacity_bytes>=q.capacity_bytes);}
 s.record(b).unwrap()
}
fn old_done(s:&mut old::ArrayOverlapSweep,budget:usize)->bool{
 for _ in 0..100_000 {let(w,status)=s.advance(budget);assert!(w<=budget);match status{old::OverlapStatus::Pending=>{},old::OverlapStatus::Clear=>return false,old::OverlapStatus::Overlapping=>return true}}
 panic!("old sweep stalled")
}
fn new_done(s:&mut staged::ArrayOverlapSweep,budget:usize)->bool{
 for _ in 0..100_000 {
  let category=staged::expected_category(s);let(receipt,status)=s.advance_charged(budget);
  assert!(receipt.total()<=budget);
  if budget==1 {
   let amounts=[receipt.left_edges,receipt.predecessor_nodes,receipt.heap_levels,receipt.expiry_removals,receipt.selections,receipt.rectangle_applications];
   for (i,&amount) in amounts.iter().enumerate(){assert_eq!(amount,usize::from(category==Some(i)));}
  }
  match status{staged::OverlapStatus::Pending=>{},staged::OverlapStatus::Clear=>return false,staged::OverlapStatus::Overlapping=>return true}
 }
 panic!("new sweep stalled")
}
fn mixed_done(s:&mut staged::ArrayOverlapSweep,mut seed:u32)->bool{
 for _ in 0..100_000 {
  seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
  let budget=[0,1,2,7][(seed>>16) as usize%4];
  let(w,status)=s.advance(budget);assert!(w<=budget);
  match status{staged::OverlapStatus::Pending=>{},staged::OverlapStatus::Clear=>return false,staged::OverlapStatus::Overlapping=>return true}
 }
 panic!("mixed-budget sweep stalled")
}
fn main(){
 for (target,candidates,expected) in [NEUTRAL_CASES] {
  let mut sweep=staged::ArrayOverlapSweep::default();assert!(feed_new(&mut sweep,target));let mut duplicate=false;
  for candidate in candidates{duplicate|=!feed_new(&mut sweep,candidate);}
  assert_eq!(new_done(&mut sweep,1)||duplicate,expected);
 }
 let mut seed=17u32;
 for count in 0..160 {
  let mut rectangles=Vec::new();
  for _ in 0..count {
   let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>16)%200};
   let(r,c,h,w)=(next(),next(),next()%5,next()%5);rectangles.push([r,c,r+h,c+w]);
  }
  for budget in [1,2,7,64] {
   let(mut a,mut b)=(old::ArrayOverlapSweep::default(),staged::ArrayOverlapSweep::default());
   let mut seen:Vec<[u32;4]>=Vec::new();let mut duplicate=false;let mut oracle=false;
   for &item in &rectangles {
    let repeated=seen.contains(&item);
    assert_eq!(feed_old(&mut a,item),!repeated);assert_eq!(feed_new(&mut b,item),!repeated);
    if repeated {duplicate=true;continue}
    oracle|=seen.iter().any(|r|r[0]<=item[2]&&item[0]<=r[2]&&r[1]<=item[3]&&item[1]<=r[3]);seen.push(item);
   }
   assert_eq!(old_done(&mut a,budget),oracle);
   assert_eq!(new_done(&mut b,budget),oracle);
   let mut mixed=staged::ArrayOverlapSweep::default();
   for &item in &rectangles {let _=feed_new(&mut mixed,item);}
   assert_eq!(mixed_done(&mut mixed,seed),oracle);
   let _=duplicate;
  }
 }
 let mut a=old::ArrayOverlapSweep::default();let mut b=staged::ArrayOverlapSweep::default();
 for r in (1..=64).rev(){let v=[r,0,r,0];assert!(feed_old(&mut a,v));assert!(feed_new(&mut b,v));}
 let expected=staged::next_left(&b).expect("balanced tree has left edge");
 assert_eq!(b.advance(0),(0,staged::OverlapStatus::Pending));
 assert_eq!(b.advance(1),(1,staged::OverlapStatus::Pending));
 assert_eq!(staged::walk(&b),Some(expected));
 assert_eq!(feed_new(&mut b,[1,0,1,0]),false);
 assert_eq!(staged::walk(&b),Some(expected));
 let extra=[0,5,0,5];assert!(feed_old(&mut a,extra));assert!(feed_new(&mut b,extra));
 assert_eq!(staged::walk(&b),None);
 assert_eq!(old_done(&mut a,1),new_done(&mut b,1));
 let mut c=staged::ArrayOverlapSweep::default();
 for r in 1..=64{assert!(feed_new(&mut c,[r,0,r,0]));}
 assert!(staged::next_left(&c).is_some());c.advance(1);assert!(staged::walk(&c).is_some());
 let amount=c.next_release_bytes();assert!(amount>0);assert_eq!(c.release_storage(amount-1),0);assert!(staged::walk(&c).is_some());assert_eq!(c.release_storage(amount),amount);
 assert_eq!(staged::walk(&c),None);assert_eq!(staged::pending(&c),None);
 let mut d=staged::ArrayOverlapSweep::default();
 for col in 0..64 {assert!(feed_new(&mut d,[1,col*2,1,col*2]));}
 for _ in 0..100_000 {if staged::choice(&d).is_some(){break;} assert_ne!(d.advance(1).1,staged::OverlapStatus::Clear);}
 let (selected,next,pred)=staged::choice(&d).expect("predecessor search was reached");
 let before=staged::state(&d);let pointer=staged::buffer(&d);
 assert_eq!(d.advance(0),(0,staged::OverlapStatus::Pending));
 assert_eq!(staged::state(&d),before);
 assert_eq!(d.advance(1),(1,staged::OverlapStatus::Pending));
 assert_eq!(staged::state(&d),(Some(selected),next,pred));
 assert_eq!(staged::buffer(&d),pointer);
 let duplicate=staged::selected_bounds(&d);
 assert!(!feed_new(&mut d,duplicate));
 assert_eq!(staged::state(&d),(Some(selected),next,pred));
 assert!(feed_new(&mut d,[1,200,1,200]));
 assert_eq!(staged::state(&d),(None,None,None));
 assert!(!new_done(&mut d,1));
 let mut e=staged::ArrayOverlapSweep::default();
 for col in 0..64 {assert!(feed_new(&mut e,[1,col*2,1,col*2]));}
 for _ in 0..100_000 {if staged::choice(&e).is_some(){break;}e.advance(1);}
 assert!(staged::choice(&e).is_some());
 let amount=e.next_release_bytes();assert_eq!(e.release_storage(amount-1),0);assert!(staged::choice(&e).is_some());
 assert_eq!(e.release_storage(amount),amount);assert_eq!(staged::state(&e),(None,None,None));
 let mut f=staged::ArrayOverlapSweep::default();
 for col in 0..32 {assert!(feed_new(&mut f,[1,col*2,1,col*2]));}
 assert!(feed_new(&mut f,[10,0,10,0]));
 for _ in 0..100_000 {if staged::expiry(&f).1.is_some(){break;} assert_ne!(f.advance(1).1,staged::OverlapStatus::Clear);}
 let (expired,sift,active)=staged::expiry(&f);assert!(expired.is_some()&&sift.is_some());
 let before=staged::heap(&f);let pointer=staged::buffer(&f);let (next,expected)=staged::expected_sift(&f);
 assert_eq!(f.advance(0),(0,staged::OverlapStatus::Pending));
 assert_eq!(staged::heap(&f),before);assert_eq!(staged::expiry(&f),(expired,sift,active));
 assert_eq!(f.advance(1),(1,staged::OverlapStatus::Pending));
 assert_eq!(staged::heap(&f),expected);assert_eq!(staged::expiry(&f),(expired,next,active));assert_eq!(staged::buffer(&f),pointer);
 let saved=staged::expiry(&f);let heap=staged::heap(&f);
 assert!(f.reserve(staged::OverlapStorage::Nodes(usize::MAX)).is_err());
 assert_eq!(staged::expiry(&f),saved);assert_eq!(staged::heap(&f),heap);assert_eq!(staged::buffer(&f),pointer);
 let duplicate=staged::pending_bounds(&f);assert!(!feed_new(&mut f,duplicate));
 assert_eq!(staged::expiry(&f),saved);assert_eq!(staged::heap(&f),heap);
 assert!(feed_new(&mut f,[10,200,10,200]));
 assert_eq!(staged::expiry(&f),saved);assert_eq!(staged::heap(&f),heap);
 assert!(!mixed_done(&mut f,29));
 let mut g=staged::ArrayOverlapSweep::default();
 for col in 0..32 {assert!(feed_new(&mut g,[1,col*2,1,col*2]));}
 assert!(feed_new(&mut g,[10,0,10,0]));
 for _ in 0..100_000 {if staged::expiry(&g).1.is_some(){break;}g.advance(1);}
 assert!(staged::expiry(&g).1.is_some());let amount=g.next_release_bytes();
 assert_eq!(g.release_storage(amount-1),0);assert!(staged::expiry(&g).1.is_some());
 assert_eq!(g.release_storage(amount),amount);assert_eq!(staged::expiry(&g),(None,None,None));
 let(mut legacy,mut typed)=(staged::ArrayOverlapSweep::default(),staged::ArrayOverlapSweep::default());
 for col in 0..100 {let b=[1,col*2,1,col*2];assert!(feed_new(&mut legacy,b));assert!(feed_new(&mut typed,b));}
 for turn in 0..100_000 {
  let budget=[0,1,2,7][turn%4];let (work,status)=legacy.advance(budget);let(receipt,other)=typed.advance_charged(budget);
  assert_eq!(work,receipt.total());assert_eq!(status,other);
  assert_eq!(staged::state(&legacy),staged::state(&typed));assert_eq!(staged::expiry(&legacy),staged::expiry(&typed));assert_eq!(staged::heap(&legacy),staged::heap(&typed));
  if status!=staged::OverlapStatus::Pending{break}
 }
}
'''
law=law.replace("NEUTRAL_CASES",fixture)
gen=ticket/"🗑️generated"
gen.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="overlap-left-",dir=gen) as work:
    work=Path(work)
    staged=work/"staged.rs"
    subprocess.run([sys.executable,str(ticket/"stage-xlsx-overlap-receipt.py"),str(staged)],check=True)
    data=staged.read_text()
    data=data[data.index("use std::cmp"):data.index("#[cfg(test)]")]
    harness=work/"law.rs"
    harness.write_text("#![allow(dead_code)]\nmod old {"+original+"}\nmod staged {"+data+probe+"}\n"+law)
    binary=work/("law.exe" if sys.platform=="win32" else "law")
    subprocess.run(["rustc","--edition=2024","-Awarnings",str(harness),"-o",str(binary)],check=True,timeout=60)
    subprocess.run([str(binary)],check=True,timeout=20)
    subprocess.run(["rustc","--edition=2024","-Zunpretty=ast-tree",str(staged)],env={**os.environ,"RUSTC_BOOTSTRAP":"1"},stdout=subprocess.DEVNULL,check=True,timeout=60)
print("live versus staged overlap, exact typed charges, source custody, failure and retirement passed")
