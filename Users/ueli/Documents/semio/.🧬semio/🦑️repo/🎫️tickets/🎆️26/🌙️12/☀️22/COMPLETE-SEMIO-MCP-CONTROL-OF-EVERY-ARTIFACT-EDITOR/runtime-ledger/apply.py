#!/usr/bin/env python3
"""📒️ Source stock accounting on the fields instead of a snapshot per call. Usage: apply.py live|copy|--root <tree> [--check]."""
import os, sys

ROOT = "/Users/ueli/Documents/semio"
USAGE = "usage: apply.py live|copy|--root <tree> [--check]"
args = sys.argv[1:]
CHECK = args[-1:] == ["--check"]
if CHECK:
    args = args[:-1]
if args in (["live"], ["copy"]):
    BASE, TARGET = {"live": ROOT, "copy": ROOT + "/.cache/native-mcp/src"}[args[0]], args[0]
elif len(args) == 2 and args[0] == "--root" and os.path.isdir(args[1]):
    BASE, TARGET = os.path.abspath(args[1]), args[1]
else:
    sys.exit(USAGE)
BUDGET = "🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/🦀️.rs"
LAW = "🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/🧪️tests/🦀️.rs"

REMAINING_OLD = """self.origin.as_ref().ok_or_else(||refused(E::STOCK_ABSENT))?;self.snapshot().remaining()}
 pub fn record_retained(&mut self,progress:P)->Result<(),ValueError>{if self.origin.is_none(){return Ok(())}let mut state=self.snapshot();let issue=state.advance_retained(progress);self.spent=state.spent;if let Some(issue)=issue{"""
REMAINING_NEW = """if self.origin.is_none(){return Err(refused(E::STOCK_ABSENT))}
  let(grant,fuel)=self.live_stock();let spent=self.spent;
  if !spent.fits(grant)||self.work>u128::from(fuel){return Err(refused("original return source spent exceeds its original stock"))}
  let fuel=fuel-u64::try_from(self.work).map_err(|_|refused("original return source CPU extent overflow"))?;
  Ok((RetainedCloneGrant{
   maximum_items:(grant.maximum_items-spent.copied_items).checked_sub(self.held_items).ok_or_else(||refused("original return holds exceed retained lifetime stock"))?,
   maximum_copy_bytes:(grant.maximum_copy_bytes-spent.copied_bytes).checked_sub(self.held_copy_bytes).ok_or_else(||refused("original return copy holds exceed retained lifetime stock"))?,
   maximum_release_bytes:(grant.maximum_release_bytes-spent.released_bytes).checked_sub(self.held_release_bytes).ok_or_else(||refused("original return release holds exceed retained lifetime stock"))?,
   maximum_capacity_bytes:(grant.maximum_capacity_bytes-spent.retained_capacity_bytes).checked_sub(self.held_capacity_bytes).ok_or_else(||refused("original return capacity holds exceed retained lifetime stock"))?,
   maximum_depth:grant.maximum_depth,
  },fuel.checked_sub(self.held_fuel).ok_or_else(||refused("original return holds exceed original CPU stock"))?))
 }
 /// 📏️ The granted stock and fuel of the origin a claim is measured against; zero while none is visible.
 #[inline]
 fn live_stock(&self)->(RetainedCloneGrant,u64){
  let live=if self.origin_commit.is_some()&&self.origin_prior.is_none(){self.origin.as_ref()}else{self.visible_origin()};
  live.map_or((RetainedCloneGrant{maximum_items:0,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:0},0),|origin|(origin.granted(),origin.fuel()))
 }
 /// ⚖️ Whether spent and held stock of every currency stays within the live grant.
 #[inline]
 fn retained_within(&self,grant:RetainedCloneGrant)->bool{
  let within=|spent:usize,held:usize,maximum:usize|spent.checked_add(held).is_some_and(|total|total<=maximum);
  within(self.spent.copied_items,self.held_items,grant.maximum_items)&&within(self.spent.copied_bytes,self.held_copy_bytes,grant.maximum_copy_bytes)&&within(self.spent.released_bytes,self.held_release_bytes,grant.maximum_release_bytes)&&within(self.spent.retained_capacity_bytes,self.held_capacity_bytes,grant.maximum_capacity_bytes)
 }
 /// ⛽️ Whether spent and held work stays within the live fuel.
 #[inline]
 fn work_within(&self,fuel:u64)->bool{self.work.checked_add(u128::from(self.held_fuel)).is_some_and(|work|work<=u128::from(fuel))}
 pub fn record_retained(&mut self,progress:P)->Result<(),ValueError>{if self.origin.is_none(){return Ok(())}
  let issue=match self.spent.checked_add(progress){Err(_)=>Some(OriginalReturnLedgerIssue::ReceiptOverflow),Ok(spent)=>{self.spent=spent;let(grant,fuel)=self.live_stock();if !self.retained_within(grant){Some(OriginalReturnLedgerIssue::OwnershipExceeded)}else{(!self.work_within(fuel)).then_some(OriginalReturnLedgerIssue::WorkExceeded)}}};
  if let Some(issue)=issue{"""

IMPORT_OLD = "OriginalReturnEscrowAccounting as M,OriginalReturnEscrowRow,"
IMPORT_NEW = "OriginalReturnEscrowAccounting as M,OriginalReturnLedgerIssue,OriginalReturnEscrowRow,"

WORK_OLD = """ pub fn record_work_exact(&mut self,work:u128)->Result<(),ValueError>{if self.origin.is_none(){return Ok(())}let mut state=self.snapshot();let issue=state.advance_work_exact(work);self.work=state.work;if let Some(issue)=issue{"""
WORK_NEW = """ pub fn record_work_exact(&mut self,work:u128)->Result<(),ValueError>{if self.origin.is_none(){return Ok(())}
  let issue=match self.work.checked_add(work){None=>Some(OriginalReturnLedgerIssue::WorkOverflow),Some(total)=>{self.work=total;let(grant,fuel)=self.live_stock();(!(self.retained_within(grant)&&self.work_within(fuel))).then_some(OriginalReturnLedgerIssue::WorkExceeded)}};
  if let Some(issue)=issue{"""

LAW_MARK = "fn accounting_on_the_fields_equals_the_snapshot_oracle_over_random_sequences"
LAW_TEXT = """
/// 🔮️ The snapshot arithmetic is the oracle: every remaining stock, refusal and recorded receipt of the field arithmetic equals it
/// over random sequences of spending, holding, returning, overrunning and succession.
#[test]
fn accounting_on_the_fields_equals_the_snapshot_oracle_over_random_sequences(){
 let mut refused_remaining=0;let mut refused_records=0;
 for seed in 1..=400u64{
  let mut state=seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
  let mut next=move|bound:u64|{state^=state<<13;state^=state>>7;state^=state<<17;state%bound.max(1)};
  let mut budget=OriginalReturnBudget::<Origin>::empty(1);let recipient=&budget as*const _ as usize;
  let stock=|next:&mut dyn FnMut(u64)->u64|RetainedCloneGrant{maximum_items:next(64)as usize,maximum_copy_bytes:next(4096)as usize,maximum_capacity_bytes:next(4096)as usize,maximum_release_bytes:next(4096)as usize,maximum_depth:8};
  if seed%8!=0{budget.bind(Origin{recipient,grant:stock(&mut next),fuel:next(512),spent:P::default(),work:0}).unwrap();}
  for step in 0..200{
   match next(8){
    0|1=>{let huge=next(32)==0;let part=|next:&mut dyn FnMut(u64)->u64,bound:u64|if huge{usize::MAX}else{next(bound)as usize};let progress=P{copied_items:part(&mut next,6),copied_bytes:part(&mut next,200),retained_capacity_bytes:part(&mut next,200),released_bytes:part(&mut next,200)};
     let mut oracle=budget.snapshot();let bound=budget.origin.is_some();let issue=if bound{oracle.advance_retained(progress)}else{None};
     let result=budget.record_retained(progress);assert_eq!(result.is_ok(),issue.is_none(),"seed {seed} step {step}");assert_eq!(budget.spent,oracle.spent,"seed {seed} step {step}");if let Err(error)=result{assert_eq!(error.kind,budget.failure.unwrap().0);refused_records+=1;}}
    2=>{let work=if next(32)==0{u128::MAX}else{u128::from(next(100))};let mut oracle=budget.snapshot();let bound=budget.origin.is_some();let issue=if bound{oracle.advance_work_exact(work)}else{None};
     assert_eq!(budget.record_work_exact(work).is_ok(),issue.is_none(),"seed {seed} step {step}");assert_eq!(budget.work,oracle.work,"seed {seed} step {step}");}
    3=>{budget.held_items=next(40)as usize;budget.held_copy_bytes=next(2500)as usize;budget.held_release_bytes=next(2500)as usize;budget.held_capacity_bytes=next(2500)as usize;budget.held_fuel=next(300);}
    4=>{budget.held_items=0;budget.held_copy_bytes=0;budget.held_release_bytes=0;budget.held_capacity_bytes=0;budget.held_fuel=0;}
    5=>{if budget.origin.is_some(){let _=budget.succeed(stock(&mut next),next(512));}}
    6=>{budget.failure=None;}
    _=>{if next(4)==0{budget.spent=P::default();budget.work=0;}}
   }
   let oracle=match budget.refusal(){Some(error)=>Err(error),None=>if budget.origin.is_none(){Err(refused(E::STOCK_ABSENT))}else{budget.snapshot().remaining()}};
   let actual=budget.remaining();if actual.is_err(){refused_remaining+=1;}
   assert_eq!(format!("{actual:?}"),format!("{oracle:?}"),"seed {seed} step {step}");
  }
 }
 assert!(refused_remaining>0&&refused_records>0,"the sequences must reach both refusals");
}
"""

def version():
    budget = open(os.path.join(BASE, BUDGET), encoding="utf-8").read()
    return "v1" if REMAINING_NEW in budget and WORK_NEW in budget else "none" if "fn live_stock" not in budget else "mixed"

if CHECK:
    print("version", version(), TARGET)
    sys.exit(0)
planned = {}
budget = open(os.path.join(BASE, BUDGET), encoding="utf-8").read()
for old, new in ((IMPORT_OLD, IMPORT_NEW), (REMAINING_OLD, REMAINING_NEW), (WORK_OLD, WORK_NEW)):
    if new not in budget:
        if budget.count(old) != 1:
            sys.exit(f"anchor {budget.count(old)}x: {old[:90]!r}")
        budget = budget.replace(old, new)
planned[os.path.join(BASE, BUDGET)] = budget
law = open(os.path.join(BASE, LAW), encoding="utf-8").read()
if LAW_MARK not in law:
    planned[os.path.join(BASE, LAW)] = law.rstrip("\n") + "\n" + LAW_TEXT
for full, text in planned.items():
    if open(full, encoding="utf-8").read() != text:
        open(full, "w", encoding="utf-8").write(text)
        print("changed", os.path.relpath(full, BASE))
print("ok", TARGET, "version", version())
