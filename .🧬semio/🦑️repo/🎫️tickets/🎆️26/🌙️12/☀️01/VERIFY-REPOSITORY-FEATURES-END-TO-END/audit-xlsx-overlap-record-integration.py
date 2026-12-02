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
pub fn record_meta(s:&ArrayOverlapSweep)->Option<([u32;4],Option<usize>,Option<(usize,Option<usize>,usize,bool,Option<usize>)>)>{
 let j=s.record_job.as_ref()?;Some((j.bounds,j.scan,j.insertion.as_ref().map(|c|(c.item,c.next,c.depth,c.descending,c.subtree))))
}
pub fn record_category(s:&ArrayOverlapSweep)->Option<usize>{
 let Some(job)=s.record_job.as_ref() else {return s.record_ready().then_some(0)};
 if job.scan.is_some(){return Some(1)}
 let Some(cursor)=job.insertion.as_ref() else {return s.next_storage().is_none().then_some(2)};
 if cursor.descending{return Some(if cursor.next.is_some(){3}else{4})}
 Some(if cursor.depth>0{5}else{6})
}
pub fn pending_meta(s:&ArrayOverlapSweep)->Option<(usize,usize,usize,usize,Option<usize>,Option<usize>,u8)>{
 let c=s.tree_remove.as_ref()?;Some((c.target,c.cursor,c.depth,c.boundary,c.successor,c.subtree,c.phase))
}
pub fn active_removal(s:&ArrayOverlapSweep)->Option<(usize,usize,usize,u8,bool)>{
 let c=s.tree_remove.as_ref()?;Some((c.target,c.cursor,c.depth,c.phase,c.active))
}
pub fn begin_active_remove(s:&mut ArrayOverlapSweep,col:u32){
 let mut current=s.active;let target=loop{let i=current.unwrap();match col.cmp(&s.nodes[i].bounds[1]){Ordering::Less=>current=s.nodes[i].left,Ordering::Greater=>current=s.nodes[i].right,Ordering::Equal=>break i}};
 s.tree_remove=Some(TreeRemove::new(target,s.active.unwrap(),true));
}
pub fn begin_test_remove(s:&mut ArrayOverlapSweep,b:[u32;4]){
 let mut current=s.pending;let target=loop{let i=current.unwrap();match b.cmp(&s.nodes[i].bounds){Ordering::Less=>current=s.nodes[i].left,Ordering::Greater=>current=s.nodes[i].right,Ordering::Equal=>break i}};
 s.tree_remove=Some(TreeRemove::new(target,s.pending.unwrap(),false));
}

pub fn heap_up(s:&ArrayOverlapSweep)->Option<usize>{s.heap_up}
pub fn heap_ptr(s:&ArrayOverlapSweep)->*const (){s.expires.as_ptr().cast()}
pub fn expected_up(s:&ArrayOverlapSweep)->(Option<usize>,Vec<(u32,usize)>){
 let mut heap=s.expires.clone();let j=s.heap_up.unwrap();let parent=(j-1)/2;
 let next=if heap[parent]<heap[j]{heap.swap(parent,j);(parent!=0).then_some(parent)}else{None};
 (next,heap.iter().map(|Reverse(x)|*x).collect())
}
pub fn insertion(s:&ArrayOverlapSweep)->Option<(usize,Option<usize>,usize,bool,Option<usize>)>{
 let c=s.active_insert.as_ref()?;Some((c.item,c.next,c.depth,c.descending,c.subtree))
}
pub fn expected_category(s:&ArrayOverlapSweep)->Option<usize>{
 if s.overlapping{return None}
 if let Some(c)=&s.tree_remove {
  return Some(match c.phase {
   0=>if (c.active && s.nodes[c.target].bounds[1]==s.nodes[c.cursor].bounds[1]) || (!c.active && s.nodes[c.target].bounds==s.nodes[c.cursor].bounds) {13}else{12},
   1=>if s.nodes[c.cursor].left.is_some(){14}else{15},
   2=>if c.depth>c.boundary{16}else{17},
   3=>18,
   4=>if c.depth>0{19}else if c.active{21}else{20},
   _=>panic!("invalid pending phase")
  });
 }
 if let Some(c)=&s.active_insert {return Some(if c.descending {if c.next.is_some(){6}else{7}}else if c.depth>0{8}else{9})}
 if s.heap_up.is_some(){return Some(11)}
 if s.ready_expiry.is_some(){return Some(10)}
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
 for _ in 0..10_000 {
  let expected=staged::record_category(s);
  let(receipt,status)=s.record_step(b,1);assert!(receipt.total()<=1);
  let amounts=[receipt.record_starts,receipt.record_scans,receipt.record_births,receipt.record_descents,receipt.record_seeds,receipt.record_balances,receipt.record_finishes];
  for(i,&amount)in amounts.iter().enumerate(){assert_eq!(amount,usize::from(expected==Some(i)));}
  match status {
   staged::OverlapRecordStatus::Progress=>{},
   staged::OverlapRecordStatus::NeedStorage(d)=>{let q=s.storage_demand(d);let a=s.reserve(d).unwrap();assert_eq!(q.copy_bytes,a.copy_bytes);assert_eq!(q.release_bytes,a.release_bytes);assert!(a.capacity_bytes>=q.capacity_bytes);},
   staged::OverlapRecordStatus::Duplicate=>return false,
   staged::OverlapRecordStatus::Inserted=>return true,
   other=>panic!("unexpected record status {other:?}"),
  }
 }
 panic!("record stalled")
}
fn feed_mixed(s:&mut staged::ArrayOverlapSweep,b:[u32;4],mut seed:u32)->bool{
 for _ in 0..10_000 {
  seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);let budget=[0,1,2,7][(seed>>16) as usize%4];
  let(receipt,status)=s.record_step(b,budget);assert!(receipt.total()<=budget);
  match status {
   staged::OverlapRecordStatus::Progress|staged::OverlapRecordStatus::NeedBudget=>{},
   staged::OverlapRecordStatus::NeedStorage(d)=>{let q=s.storage_demand(d);let a=s.reserve(d).unwrap();assert_eq!(q.copy_bytes,a.copy_bytes);assert_eq!(q.release_bytes,a.release_bytes);assert!(a.capacity_bytes>=q.capacity_bytes);},
   staged::OverlapRecordStatus::Duplicate=>return false,
   staged::OverlapRecordStatus::Inserted=>return true,
   other=>panic!("unexpected mixed record status {other:?}"),
  }
 }
 panic!("mixed record stalled")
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
   let amounts=[receipt.left_edges,receipt.predecessor_nodes,receipt.heap_levels,receipt.expiry_removal_starts,receipt.selections,receipt.rectangle_applications,receipt.active_descents,receipt.active_seeds,receipt.active_balances,receipt.active_finishes,receipt.heap_insertions,receipt.heap_up_levels,receipt.removal_descents,receipt.removal_targets,receipt.successor_descents,receipt.successor_detaches,receipt.successor_balances,receipt.successor_ready,receipt.replacement_balances,receipt.removal_balances,receipt.pending_finishes,receipt.active_removal_finishes];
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
    assert_eq!(old::pending_layout(&a),staged::pending_layout(&b));
    if repeated {duplicate=true;continue}
    oracle|=seen.iter().any(|r|r[0]<=item[2]&&item[0]<=r[2]&&r[1]<=item[3]&&item[1]<=r[3]);seen.push(item);
   }
   assert_eq!(old_done(&mut a,budget),oracle);
   assert_eq!(new_done(&mut b,budget),oracle);
   if !oracle {assert_eq!(old::layout(&a),staged::layout(&b));assert_eq!(old::heap(&a),staged::heap(&b));}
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
 let mut paused=staged::ArrayOverlapSweep::default();
 for col in 0..64{assert!(feed_new(&mut paused,[1,col*2,1,col*2]));}
 for _ in 0..100_000 {if staged::insertion(&paused).is_some_and(|x|x.1.is_some()){break;}paused.advance(1);}
 let saved=staged::insertion(&paused).expect("active insert in progress");assert!(saved.1.is_some());
 let pointer=staged::buffer(&paused);
 let (empty,status)=paused.advance_charged(0);assert_eq!(empty.total(),0);assert_eq!(status,staged::OverlapStatus::Pending);assert_eq!(staged::insertion(&paused),Some(saved));
 let (receipt,status)=paused.advance_charged(1);assert_eq!(receipt.active_descents,1);assert_eq!(receipt.total(),1);assert_eq!(status,staged::OverlapStatus::Pending);assert_eq!(staged::buffer(&paused),pointer);
 let saved=staged::insertion(&paused).unwrap();let pointer=staged::buffer(&paused);
 assert!(paused.reserve(staged::OverlapStorage::Nodes(usize::MAX)).is_err());
 assert_eq!(staged::insertion(&paused),Some(saved));assert_eq!(staged::buffer(&paused),pointer);
 let mut col=200u32;
 while !matches!(paused.next_storage(),Some(staged::OverlapStorage::Nodes(_))) {
  assert!(feed_new(&mut paused,[1,col,1,col]));col+=2;assert!(col<10000);
  assert_eq!(staged::insertion(&paused),Some(saved));
 }
 let prior=staged::buffer(&paused);
 assert!(feed_new(&mut paused,[1,col,1,col]));
 assert_ne!(staged::buffer(&paused),prior);
 assert_eq!(staged::insertion(&paused),Some(saved));assert!(!mixed_done(&mut paused,31));
 let(mut original,mut staged_tree)=(old::ArrayOverlapSweep::default(),staged::ArrayOverlapSweep::default());
 for row in 1..=256 {let col=(row*73)%257;let b=[row,col*2,1000,col*2];assert!(feed_old(&mut original,b));assert!(feed_new(&mut staged_tree,b));}
 assert!(!old_done(&mut original,7));
 let mut balances=0;
 for _ in 0..100_000 {let(receipt,status)=staged_tree.advance_charged(1);balances+=receipt.active_balances;if status!=staged::OverlapStatus::Pending{assert_eq!(status,staged::OverlapStatus::Clear);break;}}
 assert!(balances>256);assert_eq!(old::layout(&original),staged::layout(&staged_tree));
 let mut retired=staged::ArrayOverlapSweep::default();
 for col in 0..64{assert!(feed_new(&mut retired,[1,col*2,1,col*2]));}
 for _ in 0..100_000 {if staged::insertion(&retired).is_some(){break;}retired.advance(1);}
 assert!(staged::insertion(&retired).is_some());let amount=retired.next_release_bytes();
 assert_eq!(retired.release_storage(amount-1),0);assert!(staged::insertion(&retired).is_some());
 assert_eq!(retired.release_storage(amount),amount);assert!(staged::insertion(&retired).is_none());
 let mut upward=staged::ArrayOverlapSweep::default();
 for col in 0..64 {assert!(feed_new(&mut upward,[1,col*2,1000-col,col*2]));}
 for _ in 0..100_000 {if staged::heap_up(&upward).is_some(){break;} assert_ne!(upward.advance(1).1,staged::OverlapStatus::Clear);}
 let before=staged::heap(&upward);let index=staged::heap_up(&upward).expect("heap insertion paused");let pointer=staged::heap_ptr(&upward);
 let(expected_index,expected_heap)=staged::expected_up(&upward);
 let (empty,status)=upward.advance_charged(0);assert_eq!(empty.total(),0);assert_eq!(status,staged::OverlapStatus::Pending);assert_eq!(staged::heap_up(&upward),Some(index));assert_eq!(staged::heap(&upward),before);
 let(receipt,status)=upward.advance_charged(1);assert_eq!(receipt.total(),1);assert_eq!(receipt.heap_up_levels,1);assert_eq!(status,staged::OverlapStatus::Pending);assert_eq!(staged::heap_up(&upward),expected_index);assert_eq!(staged::heap(&upward),expected_heap);assert_eq!(staged::heap_ptr(&upward),pointer);
 for _ in 0..100_000 {if staged::heap_up(&upward).is_some(){break;} assert_ne!(upward.advance(1).1,staged::OverlapStatus::Clear);}
 let saved=staged::heap_up(&upward).expect("another paused heap insertion");let heap=staged::heap(&upward);let pointer=staged::heap_ptr(&upward);
 assert!(upward.reserve(staged::OverlapStorage::Expires(usize::MAX)).is_err());assert_eq!(staged::heap_up(&upward),Some(saved));assert_eq!(staged::heap(&upward),heap);assert_eq!(staged::heap_ptr(&upward),pointer);
 let demand=staged::OverlapStorage::Expires(heap.len()+1000);let quote=upward.storage_demand(demand);let actual=upward.reserve(demand).unwrap();
 assert_eq!(quote.copy_bytes,actual.copy_bytes);assert_eq!(quote.release_bytes,actual.release_bytes);assert!(actual.capacity_bytes>=quote.capacity_bytes);assert_ne!(staged::heap_ptr(&upward),pointer);assert_eq!(staged::heap_up(&upward),Some(saved));assert_eq!(staged::heap(&upward),heap);
 assert!(feed_new(&mut upward,[1,200,1000,200]));assert_eq!(staged::heap_up(&upward),Some(saved));assert!(!mixed_done(&mut upward,41));
 let mut released=staged::ArrayOverlapSweep::default();
 for col in 0..64 {assert!(feed_new(&mut released,[1,col*2,1000-col,col*2]));}
 for _ in 0..100_000 {if staged::heap_up(&released).is_some(){break;}released.advance(1);}
 assert!(staged::heap_up(&released).is_some());let amount=released.next_release_bytes();
 assert_eq!(released.release_storage(amount-1),0);assert!(staged::heap_up(&released).is_some());
 assert_eq!(released.release_storage(amount),amount);assert!(staged::heap_up(&released).is_none());
 let mut one=staged::ArrayOverlapSweep::default();let bounds=[1,0,1,0];
 let(r,status)=one.record_step(bounds,0);assert_eq!(r.total(),0);assert_eq!(status,staged::OverlapRecordStatus::NeedBudget);assert!(!one.record_in_progress());
 let(r,status)=one.record_step(bounds,1);assert_eq!(r.record_starts,1);assert_eq!(r.total(),1);assert_eq!(status,staged::OverlapRecordStatus::Progress);
 assert!(one.record_in_progress());assert!(!one.record_ready());
 let(r,status)=one.record_step([2,0,2,0],1);assert_eq!(r.total(),0);assert_eq!(status,staged::OverlapRecordStatus::Mismatch);
 assert_eq!(one.advance(1),(0,staged::OverlapStatus::Pending));
 let(r,status)=one.record_step(bounds,1);assert_eq!(r.total(),0);let staged::OverlapRecordStatus::NeedStorage(d)=status else{panic!("missing node storage")};
 assert!(one.reserve(staged::OverlapStorage::Nodes(usize::MAX)).is_err());assert!(one.record_in_progress());
 let quote=one.storage_demand(d);let effects=one.reserve(d).unwrap();assert_eq!(quote.copy_bytes,effects.copy_bytes);assert_eq!(quote.release_bytes,effects.release_bytes);
 let(r,status)=one.record_step(bounds,1);assert_eq!(r.total(),0);let staged::OverlapRecordStatus::NeedStorage(d)=status else{panic!("missing heap storage")};
 let quote=one.storage_demand(d);let effects=one.reserve(d).unwrap();assert_eq!(quote.copy_bytes,effects.copy_bytes);assert_eq!(quote.release_bytes,effects.release_bytes);
 loop {let(r,status)=one.record_step(bounds,1);assert!(r.total()<=1);if status==staged::OverlapRecordStatus::Inserted{break;}}
 assert!(one.record_ready());assert!(!feed_new(&mut one,bounds));
 for run in 0..24u32 {
  let(mut original,mut mixed)=(old::ArrayOverlapSweep::default(),staged::ArrayOverlapSweep::default());
  for i in 0..127u32{let value=(i*73+run*13)%127+1;let b=[value,0,value,0];assert_eq!(feed_old(&mut original,b),feed_mixed(&mut mixed,b,run+i+1));assert_eq!(old::pending_layout(&original),staged::pending_layout(&mixed));}
 }
 let(mut before_record,mut preserved)=(old::ArrayOverlapSweep::default(),staged::ArrayOverlapSweep::default());
 for i in 1..=31{let b=[i,0,i,0];assert!(feed_old(&mut before_record,b));assert!(feed_new(&mut preserved,b));}
 let fresh=[100,0,100,0];
 loop {let(r,status)=preserved.record_step(fresh,1);if let staged::OverlapRecordStatus::NeedStorage(d)=status{preserved.reserve(d).unwrap();}if r.record_balances>0{break;}}
 let saved=staged::record_meta(&preserved);let prior=staged::buffer(&preserved);
 assert_eq!(preserved.advance(1),(0,staged::OverlapStatus::Pending));
 let(r,status)=preserved.record_step(fresh,0);assert_eq!(r.total(),0);assert_eq!(status,staged::OverlapRecordStatus::NeedBudget);assert_eq!(staged::record_meta(&preserved),saved);
 let demand=staged::OverlapStorage::Nodes(2048);let quote=preserved.storage_demand(demand);let effects=preserved.reserve(demand).unwrap();
 assert_eq!(quote.copy_bytes,effects.copy_bytes);assert_eq!(quote.release_bytes,effects.release_bytes);assert!(effects.capacity_bytes>=quote.capacity_bytes);assert_ne!(staged::buffer(&preserved),prior);assert_eq!(staged::record_meta(&preserved),saved);
 assert!(feed_old(&mut before_record,fresh));assert!(feed_mixed(&mut preserved,fresh,79));assert_eq!(old::pending_layout(&before_record),staged::pending_layout(&preserved));
 let mut paused_record=staged::ArrayOverlapSweep::default();
 for i in 1..=31{assert!(feed_new(&mut paused_record,[i,0,i,0]));}
 let fresh=[100,0,100,0];
 loop {let(r,status)=paused_record.record_step(fresh,1);if let staged::OverlapRecordStatus::NeedStorage(d)=status{paused_record.reserve(d).unwrap();}if r.record_balances>0{break;}}
 assert!(paused_record.record_in_progress());let amount=paused_record.next_release_bytes();assert_eq!(paused_record.release_storage(amount-1),0);assert!(paused_record.record_in_progress());
 assert_eq!(paused_record.release_storage(amount),amount);assert!(!paused_record.record_in_progress());
 for selected in [1u32,33,64,96,127] {
  let(mut original,mut staged_tree)=(old::ArrayOverlapSweep::default(),staged::ArrayOverlapSweep::default());
  for i in 1..=127 {let b=[i,0,i,0];assert!(feed_old(&mut original,b));assert!(feed_new(&mut staged_tree,b));}
  let target=[selected,0,selected,0];old::test_remove(&mut original,target);staged::begin_test_remove(&mut staged_tree,target);
  assert!(!staged_tree.record_ready());let before=staged::pending_meta(&staged_tree);let pointer=staged::buffer(&staged_tree);
  let(receipt,status)=staged_tree.record_step([999,0,999,0],1);assert_eq!(receipt.total(),0);assert_eq!(status,staged::OverlapRecordStatus::Busy);
  assert_eq!(staged::pending_meta(&staged_tree),before);assert_eq!(staged::buffer(&staged_tree),pointer);
  assert!(staged_tree.reserve(staged::OverlapStorage::Nodes(usize::MAX)).is_err());assert_eq!(staged::pending_meta(&staged_tree),before);
  let (r,_)=staged_tree.advance_charged(0);assert_eq!(r.total(),0);assert_eq!(staged::pending_meta(&staged_tree),before);
  if selected==64 {
   let(r,_)=staged_tree.advance_charged(1);assert_eq!(r.total(),1);
   let state=staged::pending_meta(&staged_tree);let prior=staged::buffer(&staged_tree);
   let demand=staged::OverlapStorage::Nodes(2048);let quote=staged_tree.storage_demand(demand);let effects=staged_tree.reserve(demand).unwrap();
   assert_eq!(quote.copy_bytes,effects.copy_bytes);assert_eq!(quote.release_bytes,effects.release_bytes);assert!(effects.capacity_bytes>=quote.capacity_bytes);
   assert_ne!(staged::buffer(&staged_tree),prior);assert_eq!(staged::pending_meta(&staged_tree),state);
  }
  let mut replacement=0;
  for _ in 0..10_000 {if staged_tree.record_ready(){break;} let(r,_)=staged_tree.advance_charged(1);assert_eq!(r.total(),1);replacement+=r.replacement_balances;}
  assert!(staged_tree.record_ready());if selected==64 {assert!(replacement>0);}
  assert_eq!(old::pending_layout(&original),staged::pending_layout(&staged_tree));
 }
 for run in 0..24u32 {
  let(mut original,mut staged_tree)=(old::ArrayOverlapSweep::default(),staged::ArrayOverlapSweep::default());
  for i in 0..127u32 {let value=(i*73+run*13)%127+1;let b=[value,0,value,0];assert!(feed_old(&mut original,b));assert!(feed_new(&mut staged_tree,b));}
  let chosen=(run*31)%127+1;let target=[chosen,0,chosen,0];old::test_remove(&mut original,target);staged::begin_test_remove(&mut staged_tree,target);
  let mut seed=run+1;
  for _ in 0..10_000 {
   if staged_tree.record_ready(){break;}
   seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);let budget=[0,1,2,7][(seed>>16) as usize%4];
   let(r,_)=staged_tree.advance_charged(budget);assert!(r.total()<=budget);
  }
  assert!(staged_tree.record_ready());assert_eq!(old::pending_layout(&original),staged::pending_layout(&staged_tree));
 }
 for chosen in [0u32,32,64,96,126] {
  let(mut original,mut staged_tree)=(old::ArrayOverlapSweep::default(),staged::ArrayOverlapSweep::default());
  for i in 0..127u32{let col=(i*73)%127;let b=[1,col*2,1000,col*2];assert!(feed_old(&mut original,b));assert!(feed_new(&mut staged_tree,b));}
  assert!(!old_done(&mut original,7));assert!(!new_done(&mut staged_tree,1));
  old::test_active_remove(&mut original,chosen*2);staged::begin_active_remove(&mut staged_tree,chosen*2);
  assert!(staged_tree.record_ready());let before=staged::active_removal(&staged_tree);let pointer=staged::buffer(&staged_tree);
  let (r,_)=staged_tree.advance_charged(0);assert_eq!(r.total(),0);assert_eq!(staged::active_removal(&staged_tree),before);
  assert!(staged_tree.reserve(staged::OverlapStorage::Nodes(usize::MAX)).is_err());assert_eq!(staged::active_removal(&staged_tree),before);assert_eq!(staged::buffer(&staged_tree),pointer);
  assert!(feed_old(&mut original,[2,1000,2,1000]));assert!(feed_new(&mut staged_tree,[2,1000,2,1000]));assert_eq!(staged::active_removal(&staged_tree),before);
  if chosen==64 {
   let(r,_)=staged_tree.advance_charged(1);assert_eq!(r.total(),1);
   let state=staged::active_removal(&staged_tree);let prior=staged::buffer(&staged_tree);
   let demand=staged::OverlapStorage::Nodes(2048);let quote=staged_tree.storage_demand(demand);let effects=staged_tree.reserve(demand).unwrap();
   assert_eq!(quote.copy_bytes,effects.copy_bytes);assert_eq!(quote.release_bytes,effects.release_bytes);assert!(effects.capacity_bytes>=quote.capacity_bytes);
   assert_ne!(staged::buffer(&staged_tree),prior);assert_eq!(staged::active_removal(&staged_tree),state);
  }
  let mut finish=0;
  for _ in 0..10_000{if staged::active_removal(&staged_tree).is_none(){break;}let(r,_)=staged_tree.advance_charged(1);assert_eq!(r.total(),1);finish+=r.active_removal_finishes;}
  assert_eq!(finish,1);assert!(staged::active_removal(&staged_tree).is_none());assert_eq!(old::layout(&original),staged::layout(&staged_tree));
 }
 for run in 0..24u32 {
  let(mut original,mut staged_tree)=(old::ArrayOverlapSweep::default(),staged::ArrayOverlapSweep::default());
  for i in 0..127u32{let col=(i*73+run*13)%127;let b=[1,col*2,1000,col*2];assert!(feed_old(&mut original,b));assert!(feed_new(&mut staged_tree,b));}
  assert!(!old_done(&mut original,7));assert!(!new_done(&mut staged_tree,7));
  let chosen=((run*31)%127)*2;old::test_active_remove(&mut original,chosen);staged::begin_active_remove(&mut staged_tree,chosen);
  let mut seed=run+1;
  for _ in 0..10_000 {
   if staged::active_removal(&staged_tree).is_none(){break;}
   seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);let budget=[0,1,2,7][(seed>>16) as usize%4];
   let(r,_)=staged_tree.advance_charged(budget);assert!(r.total()<=budget);
  }
  assert!(staged::active_removal(&staged_tree).is_none());assert_eq!(old::layout(&original),staged::layout(&staged_tree));
 }
 let mut active_retired=staged::ArrayOverlapSweep::default();
 for col in 0..31{assert!(feed_new(&mut active_retired,[1,col*2,1000,col*2]));}
 assert!(!new_done(&mut active_retired,7));staged::begin_active_remove(&mut active_retired,30);active_retired.advance(1);
 assert!(staged::active_removal(&active_retired).is_some());let amount=active_retired.next_release_bytes();
 assert_eq!(active_retired.release_storage(amount-1),0);assert!(staged::active_removal(&active_retired).is_some());
 assert_eq!(active_retired.release_storage(amount),amount);assert!(staged::active_removal(&active_retired).is_none());
 let mut removed=staged::ArrayOverlapSweep::default();
 for i in 1..=31{assert!(feed_new(&mut removed,[i,0,i,0]));}
 staged::begin_test_remove(&mut removed,[16,0,16,0]);removed.advance(1);
 assert!(!removed.record_ready());let amount=removed.next_release_bytes();assert_eq!(removed.release_storage(amount-1),0);assert!(!removed.record_ready());assert_eq!(removed.release_storage(amount),amount);assert!(removed.record_ready());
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
    stage=work/"staged"
    subprocess.run([sys.executable,str(ticket/"stage-xlsx-overlap-record-integration.py"),str(stage)],check=True)
    staged=stage/"overlap.rs"
    data=staged.read_text()
    data=data[data.index("use std::cmp"):data.index("#[cfg(test)]")]
    harness=work/"law.rs"
    layout = """pub fn layout(s:&ArrayOverlapSweep)->Vec<([u32;4],Option<[u32;4]>,Option<[u32;4]>,u32)>{
        fn visit(s:&ArrayOverlapSweep,i:Option<usize>,out:&mut Vec<([u32;4],Option<[u32;4]>,Option<[u32;4]>,u32)>){
            if let Some(i)=i {let n=s.nodes[i];visit(s,n.left,out);out.push((n.bounds,n.left.map(|j|s.nodes[j].bounds),n.right.map(|j|s.nodes[j].bounds),n.height));visit(s,n.right,out);}
        }
        let mut out=Vec::new();visit(s,s.active,&mut out);out
    }"""
    pending_layout = """pub fn pending_layout(s:&ArrayOverlapSweep)->Vec<([u32;4],Option<[u32;4]>,Option<[u32;4]>,u32)>{
        fn visit(s:&ArrayOverlapSweep,i:Option<usize>,out:&mut Vec<([u32;4],Option<[u32;4]>,Option<[u32;4]>,u32)>){
            if let Some(i)=i {let n=s.nodes[i];visit(s,n.left,out);out.push((n.bounds,n.left.map(|j|s.nodes[j].bounds),n.right.map(|j|s.nodes[j].bounds),n.height));visit(s,n.right,out);}
        }
        let mut out=Vec::new();visit(s,s.pending,&mut out);out
    }"""
    old_remove = """pub fn test_remove(s:&mut ArrayOverlapSweep,b:[u32;4]){
      let mut current=s.pending;let target=loop{let i=current.unwrap();match b.cmp(&s.nodes[i].bounds){Ordering::Less=>current=s.nodes[i].left,Ordering::Greater=>current=s.nodes[i].right,Ordering::Equal=>break i}};
      s.pending=s.remove(s.pending,target,false);
    }"""
    old_active_remove = """pub fn test_active_remove(s:&mut ArrayOverlapSweep,col:u32){
      let mut current=s.active;let target=loop{let i=current.unwrap();match col.cmp(&s.nodes[i].bounds[1]){Ordering::Less=>current=s.nodes[i].left,Ordering::Greater=>current=s.nodes[i].right,Ordering::Equal=>break i}};
      s.active=s.remove(s.active,target,true);
    }"""
    harness.write_text("#![allow(dead_code)]\nmod old {"+original+layout+pending_layout+old_remove+old_active_remove+"pub fn heap(s:&ArrayOverlapSweep)->Vec<(u32,usize)>{s.expires.iter().map(|Reverse(x)|*x).collect()}"+ "}\nmod staged {"+data+probe+layout+pending_layout+"}\n"+law)
    binary=work/("law.exe" if sys.platform=="win32" else "law")
    subprocess.run(["rustc","--edition=2024","-Awarnings",str(harness),"-o",str(binary)],check=True,timeout=60)
    subprocess.run([str(binary)],check=True,timeout=20)
    for file in (staged,stage/"array-groups.rs"):
        subprocess.run(["rustc","--edition=2024","-Zunpretty=ast-tree",str(file)],env={**os.environ,"RUSTC_BOOTSTRAP":"1"},stdout=subprocess.DEVNULL,check=True,timeout=60)
print("integrated staged pending record parity, busy/storage and syntax passed")
