"""🧪 Exercise actual positional staging with borrowed and default row patches."""

import json
import subprocess
from pathlib import Path

ticket = Path(__file__).parent
source = (Path.cwd() / '🧰️framework/🛍️products/💻️os/🔨️modules/🪡️list-delta/🦀️.rs').read_text()
trait = source[source.index('pub trait RowPatch<R>'):source.index('/// 🕳️ The patch of a list whose rows are never patched')]
held = source[source.index('struct Held<R, K: KeyOf<R>>'):source.index('impl<R: Clone + PartialEq, Q: RowPatch<R>, K: KeyOf<R>> Parts')]
functions = source[source.index('    fn index_rows<'):source.index('    /// ✍️ The list this delta turns')]
cases = json.loads((ticket / 'borrowed-row-stage-cases.json').read_text())
neutral = []
for case in cases:
    patches = ','.join(f'(1,patch({value}))' for value in case['patches'])
    neutral.append(f'{{ let base = vec![Row {{ id:1, value:{case["base"]} }}]; let delta = Parts::<Row,Patch,Key> {{ removed:vec![],inserted:vec![],moved:vec![],modified:vec![{patches}] }}; assert_eq!(delta.stage_modifications(&base,()).unwrap().unwrap()[0].1.value,{case["expected"]}); }}')
out = ticket / '🗑️generated/borrowed-row-stage.rs'
out.write_text(r'''
#![allow(dead_code)]
use std::collections::HashMap;
use std::hash::Hash;
use std::cell::Cell;
type ApplyCapability = ();
#[derive(Debug, PartialEq)] struct MutationApplyError { code: &'static str, target: Vec<String> }
impl MutationApplyError {
 fn new(code: &'static str, _: &'static str) -> Self { Self { code, target: vec![] } }
 fn at(mut self, target: [String;2]) -> Self { self.target = target.into(); self }
 fn under(mut self, prefix: [String;2]) -> Self { self.target.splice(0..0, prefix); self }
}
trait KeyOf<R> { type Key: Clone + Eq + Hash + std::fmt::Debug; fn key_of(row: &R) -> Self::Key; fn retire_cold(row: R); }
type KeyOfRow<R,K> = <K as KeyOf<R>>::Key;
trait ItemList<R> { fn count(&self) -> usize; fn at(&self, index: usize) -> Option<&R>; }
impl<R> ItemList<R> for Vec<R> { fn count(&self) -> usize { self.len() } fn at(&self,index:usize) -> Option<&R> { self.get(index) } }
fn refusal(code: &'static str, message: &'static str, section: &'static str, index: usize) -> MutationApplyError { MutationApplyError::new(code,message).at([section.into(), index.to_string()]) }
''' + trait + held + r'''
struct Parts<R,Q,K: KeyOf<R>> { removed: Vec<(K::Key,usize)>, inserted: Vec<(usize,R)>, moved: Vec<(K::Key,usize,usize)>, modified: Vec<(K::Key,Q)> }
impl<R: Clone + PartialEq, Q: RowPatch<R>, K: KeyOf<R>> Parts<R,Q,K> {
''' + functions + r'''
}
thread_local! { static CLONES: Cell<usize> = const { Cell::new(0) }; static RETIRES: Cell<usize> = const { Cell::new(0) }; }
#[derive(Debug,PartialEq)] struct Row { id: u32, value: i32 }
impl Clone for Row { fn clone(&self) -> Self { CLONES.with(|x| x.set(x.get()+1)); Self { id:self.id, value:self.value } } }
struct Key;
impl KeyOf<Row> for Key { type Key = u32; fn key_of(row:&Row)->u32 { row.id } fn retire_cold(_:Row) { RETIRES.with(|x| x.set(x.get()+1)); } }
#[derive(Clone,PartialEq)] struct Patch { add:i32, borrowed:bool, identity:bool, refuse:bool }
impl RowPatch<Row> for Patch {
 fn commit_into(&self, row:&mut Row, _:()) -> Result<(),MutationApplyError> {
  if self.refuse { return Err(MutationApplyError::new("test.refused", "refused")); }
  row.value += self.add; if self.identity { row.id += 1; } Ok(())
 }
 fn stage_from(&self, row:&Row, capability:()) -> Result<Option<Row>,MutationApplyError> {
  if !self.borrowed { return Ok(None); }
  if self.refuse { return Err(MutationApplyError::new("test.refused", "refused")); }
  let mut next = Row { id: row.id, value: row.value }; self.commit_into(&mut next,capability)?; Ok(Some(next))
 }
 fn absorb(&mut self, _:Self) {} fn inverse(&self,_:&Row)->Self { self.clone() } fn is_empty(&self)->bool { false }
}
fn main() {
 let base = vec![Row { id:1, value:2 },Row { id:2,value:4 }];
 let patch = |add| Patch { add, borrowed:true, identity:false, refuse:false };
 NEUTRAL_CASES
 let mut delta = Parts::<Row,Patch,Key> { removed:vec![],inserted:vec![],moved:vec![],modified:vec![(1,patch(3)),(1,patch(5))] };
 let out = delta.stage_modifications(&base,()).unwrap().unwrap();
 assert_eq!(out[0].1.value,10); assert_eq!(base[0].value,2); assert_eq!(CLONES.with(Cell::get),0);
 delta.modified[0].1.borrowed = false; CLONES.with(|x| x.set(0));
 assert_eq!(delta.stage_modifications(&base,()).unwrap().unwrap()[0].1.value,10); assert_eq!(CLONES.with(Cell::get),1);
 delta.modified[0].1 = Patch { identity:true, ..patch(0) }; RETIRES.with(|x| x.set(0));
 let error = delta.stage_modifications(&base,()).unwrap_err();
 assert_eq!(error.code,"mutation.apply.identity-change"); assert_eq!(error.target,["modified","0"]); assert_eq!(RETIRES.with(Cell::get),1);
 delta.modified[0].1 = Patch { refuse:true, ..patch(0) };
 let error = delta.stage_modifications(&base,()).unwrap_err(); assert_eq!(error.code,"test.refused"); assert_eq!(error.target,["modified","0"]);
 delta.modified[0].1 = patch(1); delta.modified[1].1 = Patch { refuse:true, ..patch(0) }; RETIRES.with(|x| x.set(0));
 let error = delta.stage_modifications(&base,()).unwrap_err(); assert_eq!(error.target,["modified","1"]); assert_eq!(RETIRES.with(Cell::get),1);
 println!("borrowed staging preserves ordering, defaults, identity and retirement");
}
'''.replace('NEUTRAL_CASES', '\n'.join(neutral)))
binary = out.with_suffix('')
subprocess.run(['rustc', '--edition=2021', '-A', 'warnings', str(out), '-o', str(binary)], check=True)
subprocess.run([str(binary)], check=True)
