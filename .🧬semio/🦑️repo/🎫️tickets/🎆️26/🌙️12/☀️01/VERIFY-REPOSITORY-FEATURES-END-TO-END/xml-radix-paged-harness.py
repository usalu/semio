from pathlib import Path
import json, subprocess
p=Path(__file__).parent
repo=Path.cwd()
out=p/"🗑️generated"
out.mkdir(exist_ok=True)
fixture=json.loads((p/"xml-radix-membership-cases.json").read_text())
keys=", ".join("usize::MAX" if x=="max" else str(x) for x in fixture["keys"])
expected=", ".join(str(x).lower() for x in fixture["inserted"])
source=(p/"xml-radix-membership.rs").read_text()
harness=r"""
use semio_framework_value_persistent::list::PagedList;
struct RealPages { pages: PagedList<Node, {usize::MAX}>, blocked_capacity: bool, blocked_release: bool }
impl RealPages { fn new()->Self { Self { pages: PagedList::with_page_items(4), blocked_capacity:false, blocked_release:false } } }
impl NodeOwner for RealPages {
 type Error=String;
 type Control<'a>=Grant;
 fn admit(&mut self, g:&mut Grant)->Result<bool,String> { Ok(g.work > 0) }
 fn read(&mut self, index:usize, grant:&mut Grant)->Result<Reply<Node>,String> {
  let turn=self.pages.get_source_step(index,grant.work);
  Ok(match turn.result.map_err(|e|format!("{:?}",e))? { Some(node)=>Reply::Ready(*node), None=>Reply::Pending })
 }
 fn append(&mut self, node:Node, grant:&mut Grant)->Result<Reply<usize>,String> {
  if !self.pages.has_reserved_slot() {
   let bytes=self.pages.next_allocation_bytes().map_err(|e|format!("{:?}",e))?;
   if grant.capacity < bytes { self.blocked_capacity=true; return Ok(Reply::Pending); }
   self.pages.reserve_one_cold(grant.capacity).map_err(|e|format!("{:?}",e))?;
   return Ok(Reply::Pending);
  }
  if grant.work < self.pages.push_reserved_source_work_demand().map_err(|e|format!("{:?}",e))? { return Ok(Reply::Pending); }
  let index=self.pages.len(); self.pages.push_reserved(node).map_err(|_|"missing slot".to_string())?; Ok(Reply::Ready(index))
 }
 fn link(&mut self,index:usize,side:usize,child:usize,grant:&mut Grant)->Result<Reply<()>,String> {
  let turn=self.pages.get_mut_source_step(index,grant.work);
  Ok(match turn.result.map_err(|e|format!("{:?}",e))? { Some(node)=>{ assert!(node.children[side].is_none()); node.children[side]=Some(child); Reply::Ready(()) }, None=>Reply::Pending })
 }
 fn close_step(&mut self,grant:&mut Grant)->Result<Reply<()>,String> {
  if !self.pages.is_empty() {
   if grant.work < self.pages.pop_source_work_demand().map_err(|e|format!("{:?}",e))? { return Ok(Reply::Pending); }
   self.pages.pop(); return Ok(Reply::Ready(()));
  }
  if !self.pages.terminal_is_empty() {
   let bytes=self.pages.next_release_allocation_bytes().map_err(|e|format!("{:?}",e))?;
   if grant.release < bytes { self.blocked_release=true; return Ok(Reply::Pending); }
   self.pages.release_empty_page_leased(grant.release).map_err(|e|format!("{:?}",e))?;
  }
  Ok(Reply::Ready(()))
 }
 fn terminal_is_empty(&self)->bool { self.pages.terminal_is_empty() }
}
fn main() {
 let mut full=Grant { work:u64::MAX, capacity:usize::MAX, release:usize::MAX };
 let mut set=RadixMembership::new(RealPages::new());
 let keys=[KEYS]; let expected=[EXPECTED];
 for (i,key) in keys.into_iter().enumerate() {
  assert!(set.begin(key)); assert!(matches!(set.step(&mut Grant::default()).unwrap(),Step::Pending));
  if i==0 { assert!(matches!(set.step(&mut Grant {work:u64::MAX,capacity:0,release:0}).unwrap(),Step::Pending)); assert!(set.storage.blocked_capacity); }
  let mut result=None;
  for _ in 0..10000 { match set.step(&mut full).unwrap() { Step::Inserted=>{result=Some(true);break},Step::Present=>{result=Some(false);break},Step::Pending|Step::Progress=>{},other=>panic!("unexpected {:?}",other) } }
  assert_eq!(result,Some(expected[i]),"case {}",i);
 }
 set.begin_close();
 assert!(matches!(set.step(&mut Grant::default()).unwrap(),Step::Pending));
 for _ in 0..10000 { if matches!(set.step(&mut Grant {work:u64::MAX,capacity:0,release:0}).unwrap(),Step::Pending) { break; } }
 assert!(set.storage.blocked_release); assert!(!set.terminal_is_empty());
 for _ in 0..10000 { if matches!(set.step(&mut full).unwrap(),Step::Closed) { break; } }
 assert!(set.terminal_is_empty());
 for frontier in 0..200 {
  let mut interrupted=RadixMembership::new(RealPages::new()); assert!(interrupted.begin(9)); assert!(!interrupted.begin(10));
  for _ in 0..frontier { if matches!(interrupted.step(&mut full).unwrap(),Step::Inserted) { break; } }
  interrupted.begin_close(); for _ in 0..10000 { if matches!(interrupted.step(&mut full).unwrap(),Step::Closed) { break; } }
  assert!(interrupted.terminal_is_empty());
 }
 println!("real paged radix: {} authored operations, denied capacity and release, partial close passed", keys.len());
}
""".replace("KEYS",keys).replace("EXPECTED",expected)
(out/"xml-radix-paged-harness.rs").write_text(source+"\n"+harness)
base=repo/".cache/b/r/m/u/l/q7134ea/prototype/build"
rlib=base/"semio-framework-value-persistent/2763bdbaa03203a0/out/libsemio_framework_value_persistent-2763bdbaa03203a0.rmeta"
args=["rustc","--edition=2021","--emit=metadata","-Awarnings",str(out/"xml-radix-paged-harness.rs"),"--extern",f"semio_framework_value_persistent={rlib}","-o",str(out/"xml-radix-paged-harness")]
args += [arg for path in base.glob("*/*/out") for arg in ("-L",f"dependency={path}")]
result=subprocess.run(args)
if result.returncode: raise SystemExit(result.returncode)
print("radix prototype type-checked against persistent metadata")
