#!/usr/bin/env python3
"""🔁️ Guest half of actor succession on the owned ABI. Usage: apply.py live|copy (idempotent, checks every anchor before writing)."""
import os, sys

ROOT = "/Users/ueli/Documents/semio"
BASE = {"live": ROOT, "copy": ROOT + "/.cache/native-mcp/src"}[sys.argv[1]]
F = "🧰️framework/"
CONTEXT = F + "🔨️modules/🎭️actor/🎟️retained-turn/🎟️context/🦀️.rs"
CALL = F + "🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/🦀️.rs"
RECEIPT = F + "🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️receipt/🦀️.rs"
EXPORTS = F + "🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/🎭️exports/🦀️.rs"

# context: one admissibility check and one adoption, shared by succeed_step and the header turn
CHECK_OLD = """  if !self.ready||self.closing||self.source.is_none(){return Err(refusal("actor succession requires its admitted context").into())}
  if self.clock.is_some_and(|original|!std::ptr::fn_addr_eq(original,clock)){return Err(refusal("actor succession substituted its issuer clock callback").into())}
  succession.validate_for(retained,self.tenure)?;
  if self.decoder.has_pending_receiving(){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"actor succession requires a quiescent decoder").into())}
"""
CHECK_NEW = """  self.succession_admissible(retained,clock,succession)?;
"""
ADOPT_OLD = """  self.tenure=succession.successor;self.initial_grant=succession.grant;self.issued_grant=succession.grant;self.fresh_spent=Default::default();self.epoch_fresh_start=Default::default();self.work=OriginalActorTurnWork{fuel:succession.fuel,..self.work};self.work_units_spent=0;self.reserved_work=0;
  Ok(OriginalActorAdmission{ready:true,progress})
 }
"""
ADOPT_NEW = """  self.assume_successor_funds(succession);
  Ok(OriginalActorAdmission{ready:true,progress})
 }
 /// ⚖️ Answers whether this turn may hand its admitted Source over to the offered successor.
 pub fn succession_admissible(&self,retained:RetainedTurnInput,clock:fn()->Option<u64>,succession:OriginalActorSuccession)->Result<(),ValueError>{
  if !self.ready||self.closing||self.source.is_none(){return Err(refusal("actor succession requires its admitted context"))}
  if self.clock.is_some_and(|original|!std::ptr::fn_addr_eq(original,clock)){return Err(refusal("actor succession substituted its issuer clock callback"))}
  succession.validate_for(retained,self.tenure)?;
  if self.decoder.has_pending_receiving(){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"actor succession requires a quiescent decoder"))}
  Ok(())
 }
 /// 🔁️ Replaces only this Source's funds once the turn that paid for the succession has returned.
 pub fn adopt_succession(&mut self,succession:OriginalActorSuccession)->Result<(),ValueError>{
  if let Some(source)=self.source.as_ref(){source.succeed_return_stock(succession.grant,succession.fuel)?}
  self.assume_successor_funds(succession);Ok(())
 }
 fn assume_successor_funds(&mut self,succession:OriginalActorSuccession){
  self.tenure=succession.successor;self.initial_grant=succession.grant;self.issued_grant=succession.grant;self.fresh_spent=Default::default();self.epoch_fresh_start=Default::default();self.work=OriginalActorTurnWork{fuel:succession.fuel,..self.work};self.work_units_spent=0;self.reserved_work=0;
 }
"""
SLOT_OLD = """ /// 🪪️ The kernel operation whose stock funds the admitted Source now.
 pub fn tenure(&self)->Option<u64>{"""
SLOT_NEW = """ /// ⚖️ The admitted context's own answer to an offered successor.
 pub fn succession_admissible(&self,input:RetainedTurnInput,clock:fn()->Option<u64>,succession:OriginalActorSuccession)->Result<(),ValueError>{self.context.as_ref().ok_or_else(||refusal("actor succession has no admitted context"))?.succession_admissible(input,clock,succession)}
 /// 🔁️ Applies a successor whose predecessor turn has returned.
 pub fn adopt_succession(&mut self,succession:OriginalActorSuccession)->Result<(),ValueError>{self.context.as_mut().ok_or_else(||refusal("actor succession has no admitted context"))?.adopt_succession(succession)}
""" + SLOT_OLD

# entry: the reactor conditions, shared by succeed_step and the owned header turn
CALL_OLD = """  if let Err(error)=Self::plugin_budget(budget){return refused(error)}
  if budget.cancelled{return refused(ValueError::literal(ValueRefusalKind::Canceled,"actor succession cancelled"))}
  if self.has_close_failure()||self.fault.is_some()||self.retirement.is_some()||self.value_fault.is_some()||self.value_retirement.is_some()||self.cleanup_fault.is_some()||self.cleanup_fault_retirement.is_some(){return refused(refusal("actor succession refused while its original failure is retained"))}
  if self.pending_input.is_some()||self.jobs.has_source()||self.jobs.has_output()||self.jobs.output_identity().is_some(){return refused(ValueError::literal(ValueRefusalKind::OwnershipLimit,"actor succession requires a quiescent actor"))}
  self.context.succeed_step(input,budget.step_budget(),clock,succession)
 }
"""
CALL_NEW = """  if let Err(error)=self.succession_free(budget){return refused(error)}
  self.context.succeed_step(input,budget.step_budget(),clock,succession)
 }
 fn succession_free(&self,budget:semio_framework_actor::OriginalJobBudget)->Result<(),ValueError>{
  Self::plugin_budget(budget)?;
  if budget.cancelled{return Err(ValueError::literal(ValueRefusalKind::Canceled,"actor succession cancelled"))}
  if self.has_close_failure()||self.fault.is_some()||self.retirement.is_some()||self.value_fault.is_some()||self.value_retirement.is_some()||self.cleanup_fault.is_some()||self.cleanup_fault_retirement.is_some(){return Err(refusal("actor succession refused while its original failure is retained"))}
  if self.pending_input.is_some()||self.jobs.has_source()||self.jobs.has_output()||self.jobs.output_identity().is_some(){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"actor succession requires a quiescent actor"))}
  Ok(())
 }
 /// 🧾️ The owned ABI's succession turn: it is paid from the predecessor's funds and its Admission header says `ready` only
 /// when the successor is admissible; the second value tells the caller to adopt it after the header has been exposed.
 pub fn succeed_header_step(&mut self,budget:semio_framework_actor::OriginalJobBudget,clock:fn()->Option<u64>,succession:semio_framework_actor::OriginalActorSuccession,quiescent:bool)->Result<Option<(u64,bool)>,ValueError>{
  Self::plugin_budget(budget)?;
  if !self.bootstrap.source_mode(){return Err(refusal("actor succession requires its admitted context"))}
  let admissible=if quiescent{self.succession_free(budget).and_then(|()|self.context.succession_admissible(budget.input,clock,succession))}else{Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"actor succession requires a quiescent actor"))};
  let refusal=admissible.err().map(|error|error.kind);let mut answered=false;
  let word=self.dispatch_context_succession_header_step(budget.input,budget.step_budget(),clock,refusal,&mut answered)?;
  Ok(word.map(|word|(word,answered&&refusal.is_none())))
 }
 /// 🔁️ Applies the successor the last succession header announced.
 pub fn adopt_succession(&mut self,succession:semio_framework_actor::OriginalActorSuccession)->Result<(),ValueError>{self.context.adopt_succession(succession)}
"""

RECEIPT_OLD = """ pub fn dispatch_context_admit_header_step(&mut self,"""
RECEIPT_NEW = """ pub fn dispatch_context_succession_header_step(&mut self,input:RetainedTurnInput,budget:super::StepBudget,clock:fn()->Option<u64>,refusal:Option<ValueRefusalKind>,answered:&mut bool)->Result<Option<u64>,ValueError>{self.dispatch_header_step(semio_framework_actor::ActorFailureCallKind::AdmitActorContext,input,budget,clock,144,HeaderMode::Semantic,None,None,|_|Ok(None),|_,_,_,_,_|{*answered=true;Ok((OriginalActorFixedKind::Admission{ready:refusal.is_none(),refusal},()))},|cursor,call,escrow,()|OriginalActorFixedReceipt::write_to(cursor,call,escrow))}
""" + RECEIPT_OLD

WIT_OLD = """if outputs_held()||owned_input_held()||semio_plugin_reactor_jobs::has_owned_jobs(native.input.operation,native.input.generation){return Err("""
WIT_NEW = """if !actor_quiescent(native.input.operation,native.input.generation){return Err("""
OWNED_OLD = """->u64{if budget.cancelled{return semio_plugin_abi::operation_authority::owned_result::encode_refusal(ValueRefusalKind::Canceled)}let result=with_entry(|entry|entry.admit_owned_header_step("""
OWNED_NEW = """->u64{let succession=match ORIGINAL_WIT_INPUT.with(|slot|super::admitted_input::take_succession(slot)){Ok(succession)=>succession,Err(error)=>return semio_plugin_abi::operation_authority::owned_result::encode_refusal(error.kind)};if budget.cancelled{return semio_plugin_abi::operation_authority::owned_result::encode_refusal(ValueRefusalKind::Canceled)}if let Some(succession)=succession{return succeed_owned(budget,succession)}let result=with_entry(|entry|entry.admit_owned_header_step("""
HELPERS_OLD = """/// 📥️ Borrows the exact host allocation until its actual decoder Source has returned.
"""
HELPERS_NEW = """/// ⚖️ The one quiescence both admission paths require before a succession: no held output, input, event or job.
fn actor_quiescent(operation:u64,generation:u64)->bool{!outputs_held()&&!owned_input_held()&&!semio_plugin_reactor_jobs::has_owned_jobs(operation,generation)}
/// 🔁️ Recognizes the compact succession wire in the owned JSON value form and returns the pack form both paths consume.
fn succession_wire(wire:&[u8])->Option<Vec<u8>>{if wire.len()>1024||!wire.starts_with(b"{\\"operation\\":\\"succeed\\""){return None}let value=semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(std::str::from_utf8(wire).ok()?,semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;match semio_plugin_abi::actor_input_wire::ActorInputWire::from_value(&value){Ok(succession @ semio_plugin_abi::actor_input_wire::ActorInputWire::Succeed{..})=>Some(succession.encode()),_=>None}}
/// 🎟️ Moves a succession into the slot `take_succession` reads; it borrows nothing of the host wire afterwards.
fn stash_succession(succession:&[u8],cancelled:bool,cx:&mut StepContext<'_>)->Result<OriginalActorFixedKind,OriginalTurnFailure>{
 let answer=|ready,input_returned,refusal|Ok(OriginalActorFixedKind::InputAdmission{ready,input_returned,refusal});
 if cancelled{return answer(false,true,None)}
 if semio_plugin_reactor_wit_bridge::wit_bridge::event_held()||ORIGINAL_OWNED_INPUT.with(|input|input.borrow().is_some()){return answer(false,true,Some(ValueRefusalKind::OwnershipLimit))}
 let progress=RetainedCloneProgress{copied_items:1,copied_bytes:succession.len(),retained_capacity_bytes:succession.len(),..Default::default()};
 if cx.should_yield()||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return answer(false,false,None)}
 cx.consume_retained(progress)?;cx.consume_fuel(1);
 ORIGINAL_WIT_INPUT.with(|slot|slot.try_borrow_mut().map(|mut slot|*slot=Some(succession.to_vec())).map_err(|_|busy()))?;
 answer(true,true,None)
}
/// 🔁️ Answers one admitted succession over the owned header and adopts it once that header stands.
fn succeed_owned(budget:kernel::OriginalJobBudget,succession:semio_framework_actor::OriginalActorSuccession)->u64{
 let encode=semio_plugin_abi::operation_authority::owned_result::encode_refusal;
 let quiescent=actor_quiescent(budget.input.operation,budget.input.generation);
 match with_entry(|entry|entry.succeed_header_step(budget,original_job_clock,succession,quiescent)){
  Ok(Ok(Some((_,accepted))))=>{let word=expose_prepared_header();if accepted{if let Err(error)=with_entry(|entry|entry.adopt_succession(succession)).and_then(|adopted|adopted){return encode(error.kind)}}word},
  Ok(Ok(None))=>{let held=semio_plugin_abi::actor_input_wire::ActorInputWire::Succeed{succession}.encode();ORIGINAL_WIT_INPUT.with(|slot|*slot.borrow_mut()=Some(held));encode(ValueRefusalKind::WorkLimit)},
  Ok(Err(error))|Err(error)=>encode(error.kind),
 }
}
""" + HELPERS_OLD
STASH_OLD = """|cx|{
  if ORIGINAL_OWNED_INPUT.with(|slot|slot.borrow().as_ref().is_some_and(|owner|owner.refuses_wire_loan(wire,budget.cancelled))){"""
STASH_NEW = """|cx|{
  if let Some(succession)=succession_wire(wire){return stash_succession(&succession,budget.cancelled,cx)}
  if ORIGINAL_OWNED_INPUT.with(|slot|slot.borrow().as_ref().is_some_and(|owner|owner.refuses_wire_loan(wire,budget.cancelled))){"""

EDITS = {
    CONTEXT: [(CHECK_OLD, CHECK_NEW), (ADOPT_OLD, ADOPT_NEW), (SLOT_OLD, SLOT_NEW)],
    CALL: [(CALL_OLD, CALL_NEW)],
    RECEIPT: [(RECEIPT_OLD, RECEIPT_NEW)],
    EXPORTS: [(WIT_OLD, WIT_NEW), (OWNED_OLD, OWNED_NEW), (HELPERS_OLD, HELPERS_NEW), (STASH_OLD, STASH_NEW)],
}

planned = {}
for path, edits in EDITS.items():
    full = os.path.join(BASE, path)
    text = open(full, encoding="utf-8").read()
    for old, new in edits:
        if new in text:
            continue
        if text.count(old) != 1:
            sys.exit(f"anchor {text.count(old)}x in {path}: {old[:90]!r}")
        text = text.replace(old, new)
    planned[full] = text
for full, text in planned.items():
    if open(full, encoding="utf-8").read() != text:
        open(full, "w", encoding="utf-8").write(text)
        print("changed", os.path.relpath(full, BASE))
print("ok", sys.argv[1])
