"""🧪 Exercise live array mutation pages with the real Store page and row accounting."""
from pathlib import Path
import json
import re
import sqlite3
import runpy
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
case = json.loads((ticket / 'xlsx-array-publication-pages-law.json').read_text())
with sqlite3.connect(':memory:') as oracle:
    oracle.execute('CREATE TABLE mutation (inverse INTEGER NOT NULL)')
    inverse = [case['inverseRows']['creation']] + [case['inverseRows']['cache']] * (case['mutationCount'] - 1)
    oracle.executemany('INSERT INTO mutation VALUES (?)', [(count,) for count in inverse])
    rows = oracle.execute('SELECT COUNT(*) + SUM(inverse) FROM mutation').fetchone()[0]
    assert rows == case['declaredRows']
parts = runpy.run_path(str(ticket / 'audit-xlsx-store-scratch-wrapper.py'))
host = parts['host']
body = parts['body']
head = parts['head']
editor = parts['editor']
store = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item').resolve()
pages = (store / '📬️publication/📦️input-pages/🦀️.rs').read_text().split('#[cfg(test)]')[0]
pages = re.sub(r'^//!.*\n|^#\[derive\(semio_framework_value::RetireOwned\)\]\n', '', pages, flags=re.MULTILINE)
footprint = (store / '🦀️.rs').read_text()
footprint = footprint[footprint.index('use protocol::Mutation;'):footprint.index('/// 🎟️ One scheduler grant.')]
footprint = footprint.replace('use protocol::Mutation;', 'use crate::{Mutation,VcsError};').replace('use semio_os_vcs::VcsError;\n', '')
footprint = re.sub(r'^#\[value\(.*\)\]\n', '', footprint, flags=re.MULTILINE)
footprint = footprint.replace(', semio_framework_value::ToValue, semio_framework_value::FromValue', '')
footprint = footprint.replace('use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};\n', '')

body = body.replace('pub mod os_store{pub mod snapshot_read{',
    'pub mod os_store{ pub mod one_item{pub use crate::footprint::*;}'
    'pub mod one_item_publication{pub use crate::stored_pages::ArtifactMutationPages;} pub mod snapshot_read{')
host = host.replace('pub mod snapshot { pub use crate::XlsxSnapshot; } pub mod mutations {',
    'pub mod snapshot { pub use crate::{XlsxSnapshot,XlsxCellValue}; } pub mod mutations { pub use crate::XlsxMutation;')
host = host.replace('impl ErasedSnapshotRetirement for XlsxWorksheetAddress{}',
    'impl ErasedSnapshotRetirement for XlsxWorksheetAddress{}\nimpl ErasedSnapshotRetirement for stored_pages::ArtifactMutationPages<XlsxMutation>{}')
host = host.replace('pub fn artifact_retirement_admit_owned(x:&mut Option<XlsxWorksheetAddress>',
    "pub fn artifact_retirement_admit_owned<T:ErasedSnapshotRetirement+'static>(x:&mut Option<T>")
host = host.replace('impl ErasedSnapshotRetirement for XlsxWorksheetAddress{}',
    'impl ErasedSnapshotRetirement for XlsxWorksheetAddress{}\nimpl ErasedSnapshotRetirement for XlsxMutation{}\nimpl ErasedSnapshotRetirement for std::sync::Arc<XlsxSnapshot>{}')
host += """
pub fn artifact_retirement_admit_shared_lease(x:&mut Option<std::sync::Arc<XlsxSnapshot>>,p:&mut Option<Box<dyn ErasedSnapshotRetirement>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome {
    artifact_retirement_admit_owned(x,p,effect)
}
pub fn artifact_retirement_shared_lease_birth_demands(x:&Option<std::sync::Arc<XlsxSnapshot>>)->Result<RetirementDemand,ValueError>{
    artifact_retirement_owned_birth_demands(x)
}
"""
host = host.replace('pub enum ValueRefusalKind{AllocationFailed,InvariantViolated}',
    'pub enum ValueRefusalKind{AllocationFailed,InvariantViolated,InvalidValue}')

host = host.replace('retiring:bool,receipt:', 'retiring:bool,refuse_receipt:bool,receipt:')
host = host.replace('cx.receipt=p;Ok(step)', 'cx.receipt=p;if cx.refuse_receipt{return Err(ValueError::invariant(\"simulated context refusal after receipt\").into());}Ok(step)')
law = parts['law'].replace('identity:1,retiring,receipt:', 'identity:1,retiring,refuse_receipt:false,receipt:')

more = r'''
pub mod retained_clone{
 use super::*;
 pub fn retained_clone_grant_admits(g:RetainedCloneGrant,d:RetirementDemand)->bool{
  g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes&&g.maximum_depth>=d.depth
 }
}
pub enum XlsxCellValue{Formula{expr:String},Other}
pub struct CacheEdit{formula:Option<String>,restore:Option<String>,label:String}
pub struct CellEdit{node:Option<()>,value:XlsxCellValue}
pub enum XlsxMutation{CreateArrayFormula(String),UpdateArrayFormula(CacheEdit),SetCell(CellEdit),SetCalculationProperties(()),Other}
pub trait Mutation<P>{fn inverse_rows(&self)->usize;}
impl Mutation<XlsxSnapshot> for XlsxMutation{
 fn inverse_rows(&self)->usize{if matches!(self,Self::CreateArrayFormula(_)){2}else{1}}
}
pub enum VcsError{TooLarge{rows:usize,capacity:usize}}
pub struct Emit<M>{pub artifact_mutations:Vec<M>,pub artifact_mutation_pages:Option<stored_pages::ArtifactMutationPages<M>>}
impl<M> Default for Emit<M>{
 fn default()->Self{Self{artifact_mutations:Vec::new(),artifact_mutation_pages:None}}
}
fn item(n:usize)->XlsxMutation{
 if n==0{XlsxMutation::CreateArrayFormula(String::from(FORMULA))}
 else{XlsxMutation::UpdateArrayFormula(CacheEdit{formula:None,restore:None,label:n.to_string()})}
}
#[test]
fn assembled_original_pages_cross_directory_and_page_boundaries_in_authored_order(){
 use array_publication::ArrayMutationPublication;
 let (_,read)=fixture();
 let mut owner=ArrayMutationPublication::default();
 let expected=MUTATION_COUNT;
 let capacity=expected+7;
 let directory=ArrayMutationPublication::birth_demand(capacity).unwrap();
 let mut short=grant();short.maximum_capacity_bytes=directory.capacity_bytes-1;
 assert!(!owner.begin(&read,capacity,&mut test_turn(short,false)).unwrap());
 let mut cx=test_turn(grant(),false);
 assert!(owner.begin(&read,capacity,&mut cx).unwrap());
 assert_eq!(cx.marker,Some(directory.capacity_bytes));
 let mut rejected=Some(XlsxMutation::Other);
 assert!(owner.append(&read,&mut rejected,&mut test_turn(grant(),false)).is_err());
 assert!(matches!(rejected,Some(XlsxMutation::Other)));
 let mut emit=None;
 assert!(owner.finish(&read,&mut emit,&mut test_turn(grant(),false)).is_err());
 let mut pointers=Vec::new();
 let mut pages=0;
 for n in 0..expected{
  let mut input=Some(item(n));
  let original=match input.as_ref().unwrap(){
   XlsxMutation::CreateArrayFormula(s)=>s.as_ptr(),
   XlsxMutation::UpdateArrayFormula(v)=>v.label.as_ptr(),
   _=>unreachable!(),
  };
  pointers.push(original);
  for _ in 0..4 {
   let q=owner.append_demand().unwrap();
   let mut full=grant();full.maximum_capacity_bytes=full.maximum_capacity_bytes.max(q.capacity_bytes);
   let mut narrow=full;narrow.maximum_copy_bytes=q.copy_bytes-1;
   assert!(!owner.append(&read,&mut input,&mut test_turn(narrow,false)).unwrap());
   if q.capacity_bytes>0{
    let mut less=full;less.maximum_capacity_bytes=q.capacity_bytes-1;
    assert!(!owner.append(&read,&mut input,&mut test_turn(less,false)).unwrap());
   }
   let mut cx=test_turn(full,false);
   let moved=owner.append(&read,&mut input,&mut cx).unwrap();
   if cx.marker.is_some(){pages+=1;}
   if moved{assert!(input.is_none());break;}
  }
  assert!(input.is_none());
 }
 assert_eq!(pages,PAGE_COUNT);
 assert_eq!(owner.declared_rows(),DECLARED_ROWS);
 assert!(owner.finish(&read,&mut emit,&mut test_turn(grant(),false)).is_err());
 assert!(owner.seal(&read,expected+1,&mut test_turn(grant(),false)).is_err());
 let mut short=grant();short.maximum_copy_bytes=ArrayMutationPublication::seal_demand().copy_bytes-1;
 assert!(!owner.seal(&read,expected,&mut test_turn(short,false)).unwrap());
 assert!(owner.seal(&read,expected,&mut test_turn(grant(),false)).unwrap());
 assert!(owner.append(&read,&mut rejected,&mut test_turn(grant(),false)).is_err());
 let q=ArrayMutationPublication::finish_demand();
 let mut short=grant();short.maximum_copy_bytes=q.copy_bytes-1;
 assert!(!owner.finish(&read,&mut emit,&mut test_turn(short,false)).unwrap());
 assert!(owner.finish(&read,&mut emit,&mut test_turn(grant(),false)).unwrap());
 assert!(owner.terminal_is_empty());
 let emission=emit.unwrap();
 assert!(emission.artifact_mutations.is_empty());
 let pages=emission.artifact_mutation_pages.unwrap();
 assert_eq!(pages.len(),expected);
 for (n,item) in pages.into_mutations().enumerate(){
  let pointer=match item{
   XlsxMutation::CreateArrayFormula(value)=>{assert_eq!(n,0);value.as_ptr()}
   XlsxMutation::UpdateArrayFormula(value)=>{assert_eq!(value.label,n.to_string());value.label.as_ptr()}
   _=>unreachable!(),
  };
  assert_eq!(pointer,pointers[n]);
 }
}
#[test]
fn abandoned_mutation_pages_require_the_exact_issuer_for_close(){
 use array_publication::ArrayMutationPublication;
 for cut in 0..4{
  let (_,mut read)=fixture();
  let foreign=retained_source::OriginalWorksheetRead(SnapshotRead{
   owner:std::sync::Arc::clone(&read.0.owner),lease:Some((13,2,8)),generation:11,revision:[3;32],
  },11,1);
  let mut owner=ArrayMutationPublication::default();
  assert!(owner.begin(&read,2,&mut test_turn(grant(),false)).unwrap());
  let mut first=Some(item(0));
  let mut second=Some(item(1));
  assert!(owner.append(&foreign,&mut first,&mut test_turn(grant(),false)).is_err());
  for _ in 0..cut {
   let slot=if first.is_some(){&mut first}else{&mut second};
   owner.append(&read,slot,&mut test_turn(grant(),false)).unwrap();
  }
  read.0.generation+=1;
  let mut output=None;
  assert!(owner.finish(&read,&mut output,&mut test_turn(grant(),false)).is_err());
  assert!(owner.close_step(&foreign,&mut test_turn(grant(),true)).is_err());
  for _ in 0..4 {
   if owner.terminal_is_empty(){break;}
   owner.close_step(&read,&mut test_turn(grant(),true)).unwrap();
  }
  assert!(owner.terminal_is_empty());
  assert!(output.is_none());
 }
}
#[test]
fn refused_effects_park_the_original_pages_for_retirement() {
 use array_publication::ArrayMutationPublication;
 for cut in RECEIPT_REFUSAL_CUTS {
  let (_,read)=fixture();
  let mut owner=ArrayMutationPublication::default();
  let mut first=Some(item(0));
  let mut output=None;
  for turn in 0..=cut {
   let mut g=grant();
   if turn==1 {g.maximum_capacity_bytes=g.maximum_capacity_bytes.max(owner.append_demand().unwrap().capacity_bytes);}
   let mut cx=test_turn(g,false);
   cx.refuse_receipt=turn==cut;
   let result=match turn {
    0=>owner.begin(&read,1,&mut cx),
    1|2=>owner.append(&read,&mut first,&mut cx),
    3=>owner.seal(&read,1,&mut cx),
     4=>owner.finish(&read,&mut output,&mut cx),
    _=>unreachable!(),
   };
   assert_eq!(result.is_err(),turn==cut);
  }
  assert!(output.is_none(),"unacknowledged emission escaped custody at turn {cut}");
  assert!(!owner.terminal_is_empty());
  assert!(owner.append(&read,&mut first,&mut test_turn(grant(),false)).is_err());
  assert!(owner.finish(&read,&mut output,&mut test_turn(grant(),false)).is_err());
  let pending=owner.close_demand(grant().maximum_copy_bytes).unwrap();
  let mut short=grant();short.maximum_copy_bytes=pending.copy_bytes-1;
  owner.close_step(&read,&mut test_turn(short,true)).unwrap();
  let mut refusal=test_turn(grant(),true);
  refusal.refuse_receipt=true;
  assert!(owner.close_step(&read,&mut refusal).is_err());
  assert_eq!(owner.close_demand(grant().maximum_copy_bytes).unwrap().copy_bytes,pending.copy_bytes);
  assert!(!owner.terminal_is_empty()&&output.is_none());
  let mut recover=test_turn(grant(),true);
  owner.close_step(&read,&mut recover).unwrap();
  assert_eq!((recover.receipt.copied_bytes,recover.receipt.retained_capacity_bytes,recover.receipt.released_bytes),(pending.copy_bytes,0,0));
  assert!(!owner.terminal_is_empty(), "receipt acknowledgement must precede page retirement");
  for _ in 0..4 {
   if owner.terminal_is_empty(){break;}
   owner.close_step(&read,&mut test_turn(grant(),true)).unwrap();
  }
  assert!(owner.terminal_is_empty());
  assert!(output.is_none());
 }
}

'''

more += r'''
mod creation_owner_shape {
 use super::*;

 pub struct InsertionRevisionOutput(pub std::sync::Arc<XlsxSnapshot>);
 pub struct ArrayCreationTransfer(std::sync::Arc<XlsxSnapshot>);
 impl ArrayCreationTransfer { pub fn finish_demand()->RetirementDemand { RetirementDemand { copy_bytes:1,depth:1,..Default::default() } } }
 pub struct NumericPreview(pub Option<String>);

 impl NumericPreview {
  pub fn witness_array_creation(&self,proof:&InsertionRevisionOutput,_:u64,_:[u8;32],owner:&std::sync::Arc<XlsxSnapshot>,out:&mut Option<ArrayCreationTransfer>,cx:&mut StepContext<'_>) -> Result<bool,OriginalTurnFailure>{
   assert!(std::sync::Arc::ptr_eq(owner,&proof.0) && out.is_none());
   if cx.retained_grant().maximum_copy_bytes==0{return Ok(false);}
   *out=Some(ArrayCreationTransfer(std::sync::Arc::clone(owner)));
   Ok(true)
  }
  pub fn take_creation_mutation(&mut self,proof:&mut ArrayCreationTransfer,_:&retained_source::OriginalWorksheetRead,mutation:&mut Option<XlsxMutation>,alias:&mut Option<std::sync::Arc<XlsxSnapshot>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
   assert!(mutation.is_none()&&alias.is_none());
   if cx.retained_grant().maximum_copy_bytes==0{return Ok(false);}
   *alias=Some(std::sync::Arc::clone(&proof.0));
   *mutation=Some(XlsxMutation::CreateArrayFormula(self.0.take().expect("original formula")));
   Ok(true)
  }
 }
}
#[test]
fn original_creation_publication_composes_proof_rows_emission_and_retirement(){
 use creation_owner_shape::{InsertionRevisionOutput,NumericPreview};
 use creation_publication::ArrayCreationPublication;
 let (_,read)=fixture();
 let source=std::sync::Arc::new(XlsxSnapshot);
 let proof=InsertionRevisionOutput(std::sync::Arc::clone(&source));
 for cut in 0..=4 {
  let formula=String::from("SUM(A1:A3)");
  let address=formula.as_ptr();
  let mut numeric=NumericPreview(Some(formula));
  let mut owner=ArrayCreationPublication::default();
  let mut denied=grant();
  denied.maximum_copy_bytes=0;
  assert!(!owner.capture(&numeric,&proof,1,[2;32],&source,&mut test_turn(denied,false)).unwrap());
  assert!(owner.capture(&numeric,&proof,1,[2;32],&source,&mut test_turn(grant(),false)).unwrap());
  assert!(!owner.advance(&mut numeric,&read,1,&mut test_turn(denied,false)).unwrap());
  for step in 0..cut {
   assert_eq!(owner.advance(&mut numeric,&read,1,&mut test_turn(grant(),false)).unwrap(),step==3);
   if step==0 {
    let (XlsxMutation::CreateArrayFormula(expr),alias)=owner.pending_creation().unwrap() else { panic!("original creation"); };
    assert!(std::sync::Arc::ptr_eq(alias,&source));
    assert_eq!(expr.as_ptr(),address);
   }
  }
  let mut emit=None;
  if cut==4 {
   assert!(owner.seal(&read,1,&mut test_turn(grant(),false)).unwrap());
   let mut short=grant();
   short.maximum_copy_bytes=crate::array_publication::ArrayMutationPublication::finish_demand().copy_bytes-1;
   assert!(!owner.finish(&read,&mut emit,&mut test_turn(short,false)).unwrap());
   assert!(owner.finish(&read,&mut emit,&mut test_turn(grant(),false)).unwrap());
   let pages=emit.as_ref().unwrap().artifact_mutation_pages.as_ref().unwrap();
   assert_eq!(pages.len(),1);
   assert_eq!(owner.declared_rows(),3);
  }
  let mut closed=false;
  for _ in 0..12 {
   if owner.close(&read,&mut test_turn(grant(),true)).unwrap(){closed=true;break;}
  }
  assert!(closed);
 }
}
#[test]
fn original_creation_publication_keeps_recalculation_in_the_paid_gesture(){
 use creation_owner_shape::{InsertionRevisionOutput,NumericPreview};
 use creation_publication::ArrayCreationPublication;
 let (_,read)=fixture();
 let source=std::sync::Arc::new(XlsxSnapshot);
 let proof=InsertionRevisionOutput(std::sync::Arc::clone(&source));
 let mut numeric=NumericPreview(Some(String::from("SUM(A1:A3)")));
 let mut owner=ArrayCreationPublication::default();
 let mut cache=Some(XlsxMutation::UpdateArrayFormula(CacheEdit{formula:None,restore:None,label:"cache".into()}));
 let XlsxMutation::UpdateArrayFormula(cache_edit)=cache.as_ref().unwrap() else{panic!("cache");};
 let cache_pointer=cache_edit.label.as_ptr();
 let mut calculation=Some(XlsxMutation::SetCalculationProperties(()));
 let mut scalar=Some(XlsxMutation::SetCell(CellEdit{node:None,value:XlsxCellValue::Formula{expr:"A1".into()}}));
 assert!(owner.capture(&numeric,&proof,1,[2;32],&source,&mut test_turn(grant(),false)).unwrap());
 assert!(owner.append_recalculation(&read,&mut cache,&mut test_turn(grant(),false)).is_err());
 assert!(!owner.advance(&mut numeric,&read,6,&mut test_turn(grant(),false)).unwrap());
 assert!(!owner.advance(&mut numeric,&read,6,&mut test_turn(grant(),false)).unwrap());
 assert!(owner.demand(2).is_err());
 assert!(owner.advance(&mut numeric,&read,2,&mut test_turn(grant(),false)).is_err());
 for _ in 0..4 {
  if owner.advance(&mut numeric,&read,6,&mut test_turn(grant(),false)).unwrap(){break;}
 }
 assert!(owner.pending_creation().is_none());
 assert!(!owner.is_complete());
 let mut emitted=None;
 assert!(owner.finish(&read,&mut emitted,&mut test_turn(grant(),false)).is_err());
 assert!(emitted.is_none());
 let mut wrong=Some(XlsxMutation::CreateArrayFormula(String::from("2")));
 assert!(owner.append_recalculation(&read,&mut wrong,&mut test_turn(grant(),false)).is_err());
 assert!(wrong.is_some());
 let mut denied=grant();
 denied.maximum_copy_bytes=owner.demand(6).unwrap().copy_bytes-1;
 assert!(!owner.append_recalculation(&read,&mut cache,&mut test_turn(denied,false)).unwrap());
 assert!(cache.is_some());
 assert!(owner.append_recalculation(&read,&mut cache,&mut test_turn(grant(),false)).unwrap());
 assert!(!owner.is_complete());
 assert!(owner.append_recalculation(&read,&mut scalar,&mut test_turn(grant(),false)).unwrap());
 let mut out_of_order=Some(item(3));
 assert!(owner.append_recalculation(&read,&mut out_of_order,&mut test_turn(grant(),false)).is_err());
 assert!(out_of_order.is_some());
 assert!(owner.append_recalculation(&read,&mut calculation,&mut test_turn(grant(),false)).unwrap());
 let mut late_cache=Some(item(4));
 let mut late_scalar=Some(XlsxMutation::SetCell(CellEdit{node:None,value:XlsxCellValue::Formula{expr:"A1".into()}}));
 let mut duplicate=Some(XlsxMutation::SetCalculationProperties(()));
 for wrong in [&mut late_cache,&mut late_scalar,&mut duplicate] {
  assert!(owner.append_recalculation(&read,wrong,&mut test_turn(grant(),false)).is_err());
  assert!(wrong.is_some());
 }
 assert!(!owner.is_complete()&&cache.is_none()&&calculation.is_none());
 assert!(owner.seal(&read,4,&mut test_turn(grant(),false)).unwrap());
 assert!(owner.is_complete());
 assert_eq!(owner.declared_rows(),9);
 assert!(owner.finish(&read,&mut emitted,&mut test_turn(grant(),false)).unwrap());
 let emitted=emitted.unwrap();
 let mut actual=emitted.artifact_mutation_pages.as_ref().unwrap().iter();
 assert!(matches!(actual.next(),Some(XlsxMutation::CreateArrayFormula(_))));
 assert!(matches!(actual.next(),Some(XlsxMutation::UpdateArrayFormula(row)) if row.label.as_ptr()==cache_pointer));
 assert!(matches!(actual.next(),Some(XlsxMutation::SetCell(_))));
 assert!(matches!(actual.next(),Some(XlsxMutation::SetCalculationProperties(()))));
 assert!(actual.next().is_none());
 for _ in 0..8 {
  if owner.close(&read,&mut test_turn(grant(),true)).unwrap(){break;}
 }
 assert!(owner.is_retired());
}

'''

more += '\n' + '\n'.join((
    f"const MUTATION_COUNT: usize = {case['mutationCount']};",
    f"const PAGE_COUNT: usize = {case['pageCount']};",
    f"const DECLARED_ROWS: usize = {case['declaredRows']};",
    f"const RECEIPT_REFUSAL_CUTS: [usize; {len(case['receiptRefusalCuts'])}] = {list(range(len(case['receiptRefusalCuts'])))};",
    f"const FORMULA: &str = {json.dumps(case['formula'])};",
)) + '\n'

with tempfile.TemporaryDirectory(prefix='array-publication-', dir=ticket / '🗑️generated') as work:
    place = Path(work)
    code = editor.parent / '🧵️retained-source/array-publication.rs'
    scratch = editor / '🔎️lookup/scratch.rs'
    authority = editor / '🔎️lookup/authority.rs'
    composed = (editor.parent / 'array-creation-publication.rs').read_text()
    start = composed.index('use semio_framework_value')
    end = composed.index('use std::sync::Arc;', start) + len('use std::sync::Arc;')
    imports = ("use super::*; use std::sync::Arc; use crate::array_publication::ArrayMutationPublication;"
        "use crate::creation_owner_shape::{InsertionRevisionOutput,ArrayCreationTransfer,NumericPreview};"
        "use crate::retained_source::OriginalWorksheetRead;"
        "use crate::os_store::snapshot_read::*; use crate::retained_command::__job::*;")
    composed = composed[:start] + imports + composed[end:]
    source = place / 'law.rs'
    source.write_text(head + body + host +
        f'\nmod stored_pages {{\n{pages}\n}}\nmod footprint {{\n{footprint}\n}}\n'
        f'#[path = "{scratch}"] pub mod scratch;\n#[path = "{authority}"] pub mod authority;\n' +
        parts['lookup'] + law + more + f'\n#[path = "{code}"] mod array_publication;\n' + 'mod creation_publication {\n'+composed+'\n}\n')
    executable = place / ('law.exe' if sys.platform == 'win32' else 'law')
    subprocess.run([shutil.which('rustc'), '--edition=2021', '--test', '-Awarnings', str(source), '-o', str(executable)], check=True, timeout=30)
    subprocess.run([str(executable)], check=True, timeout=10)
