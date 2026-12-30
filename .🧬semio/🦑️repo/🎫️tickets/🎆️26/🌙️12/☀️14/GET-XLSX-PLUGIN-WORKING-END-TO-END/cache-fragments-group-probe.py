from pathlib import Path
import subprocess
p=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧮️workbook-formulas/sheet-groups.rs')
s=p.read_text();start=s.index('    pub(super) fn contains_held_cell(');end=s.index('    /// ➡️ Advances only after',start);method=s[start:end]
preamble=r'''
use std::cell::Cell;
#[derive(Debug)]struct ValueError;impl ValueError{fn invariant(_:&'static str)->Self{Self}}
struct StepContext<'a>{_p:std::marker::PhantomData<&'a ()>}
struct Target;
mod sheet_cells{use super::*;pub struct Position{pub row:u32,pub col:u32}pub struct Ref{pub position:Position}pub struct SheetCellWork<'a,'b,'c>{pub(super) target:&'a Target,pub row:u32,pub col:u32,pub _p:std::marker::PhantomData<(&'b (),&'c ())>}impl SheetCellWork<'_,'_,'_>{pub fn cell(&self,_:&StepContext<'_>)->Result<Option<Ref>,ValueError>{Ok(Some(Ref{position:Position{row:self.row,col:self.col}}))}}}
mod groups{use super::*;pub struct Group{pub bounds:[u32;4]}pub struct SheetGroupWork<'a>{pub target:&'a Target,pub live:Cell<bool>,pub bounds:[u32;4]}impl SheetGroupWork<'_>{fn current(&self,_:&StepContext<'_>)->Result<(),ValueError>{if self.live.get(){Ok(())}else{Err(ValueError)}}fn group(&self,_:&StepContext<'_>)->Result<Option<Group>,ValueError>{Ok(Some(Group{bounds:self.bounds}))}
'''
tests=r'''
}}
#[test] fn group_requires_same_target_held_group_and_inclusive_bounds(){let a=Target;let b=Target;let cx=StepContext{_p:std::marker::PhantomData};let group=groups::SheetGroupWork{target:&a,live:Cell::new(true),bounds:[2,1,4,3]};let cell=|target,row,col|sheet_cells::SheetCellWork{target,row,col,_p:std::marker::PhantomData};assert!(group.contains_held_cell(&cell(&a,2,1),&cx).unwrap());assert!(group.contains_held_cell(&cell(&a,4,3),&cx).unwrap());assert!(!group.contains_held_cell(&cell(&a,5,3),&cx).unwrap());assert!(!group.contains_held_cell(&cell(&b,2,1),&cx).unwrap());group.live.set(false);assert!(group.contains_held_cell(&cell(&a,2,1),&cx).is_err());}
'''
# Nonzero targets ensure different references have distinct addresses.
preamble=preamble.replace('struct Target;','struct Target(u8);');tests=tests.replace('let a=Target;let b=Target;','let a=Target(1);let b=Target(2);')
out=Path(__file__).parent/'🗑️generated/cache-fragments-group-probe'
r=subprocess.run(['rustc','--crate-name','cache_fragment_group_probe','--edition','2021','--test','-','-o',str(out)],input=preamble+method+tests,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],text=True,capture_output=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
