from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent;out=ticket/'🗑️generated';parent=out/'wgpu-mounted-canvas-native-frame-current-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='ad9b370cc42868345b72caa223bd65d9df059a28b5fe27f8dec90591df1fbaf9'
path=Path('🧰️framework/🔨️modules/🧵️job/⏱️context/🎟️source/🦀️.rs')
old=path.read_text()
with ZipFile(parent) as z: manifest=json.loads(z.read('stage.json')); assert 'tree/'+str(path) not in z.namelist()
anchor='pub(crate) fn narrowed_ceiling(cx:&StepContext<'
position=old.index(anchor)
method='''#[cfg(not(target_arch="wasm32"))]
impl StepContext<'_> {
 /// 🤝 Borrows the exact current Source turn with one separately owned decoder.
 pub fn lend_same_source_decoder_turn<T:Copy>(
  &mut self, decoder:&mut super::OriginalJobDecodeOwner, requested:RetainedCloneGrant,
  scope_refusal:&mut Option<ValueError>, receipt_refusal:&mut Option<ValueError>,
  run:impl for<'turn> FnOnce(&mut StepContext<'turn>)->Result<T,OriginalTurnFailure>,
 )->Result<(Result<T,OriginalTurnFailure>,RetainedCloneProgress,RetainedCloneProgress),OriginalTurnFailure>{
  let cx=self;
  if scope_refusal.is_some()||receipt_refusal.is_some(){return Err(refused("same-source decoder refusal slot occupied").into())}
  if cx.original_decoder.is_some(){return Err(refused("original decoder is already attached").into())}
  if cx.receiving.issued().is_some(){return Err(refused("outer receiving scope is still active").into())}
  if cx.native_weak_parent.is_some(){return Err(refused("same-source decoder does not support a weak native parent").into())}
  let child_parent=cx.source_parent.ok_or_else(||refused("same-source decoder requires original parent"))?;
  let before=cx.retained_progress();let original=OriginalRetainedLoanIdentity::capture(cx);let grant=narrowed_ceiling(cx,requested)?;
  let fuel=cx.fuel_remaining;let work=cx.work_units_spent;let clock=cx.clock.get();let source_epoch=cx.source_epoch;
  let payload_page_granted=cx.payload_page_granted;let stage=cx.stage;let reserved_progress=cx.reserved_return_progress;
  let reserved_work=cx.reserved_return_work;let total_fuel=cx.original_total_fuel;let absolute_deadline=cx.original_absolute_deadline_us();
  let budget=StepBudget{fuel,deadline_us:cx.deadline_us,retained:grant};
  let(result,settlement,matched,remaining,returned_clock,returned_blocked,returned_page,returned_stage,returned_cpu,returned_reserved_progress,returned_reserved_work)={
   let turn=cx.source_turn.as_ref().map(|turn|turn.token()).ok_or_else(||refused("same-source decoder requires original turn"))?;
   let returns=OriginalReturnBudgetReference::Borrowed(cx.return_budget.as_mut().ok_or_else(||refused("same-source decoder requires original return budget"))?.get_mut());
   let mut child=child_parent.borrow_context_with_return(budget,cx.now_us,cx.preview_sequence,cx.retained_progress,returns,Some(turn))?.with_original_decoder(decoder);
   child.work_units_spent=work;child.reserved_return_progress=reserved_progress;child.reserved_return_work=reserved_work;child.clock.set(clock);child.source_epoch=source_epoch;
   child.original_retirement=cx.original_retirement;child.original_clock_binding=cx.original_clock_binding;child.original_total_fuel=total_fuel;
   child.original_total_work_start=cx.original_total_work_start;child.original_absolute_deadline=absolute_deadline;
   child.original_total_retained=cx.original_total_retained;child.original_total_retained_start=cx.original_total_retained_start;child.original_total_retained_bound=cx.original_total_retained_bound;child.retained_policy=cx.retained_policy;
   child.semantic_step_limit=cx.semantic_step_limit;child.loan_deadline_us=cx.loan_deadline_us;child.issued_ceiling=cx.issued_ceiling;child.issued_start=cx.issued_start;child.replacement_current=cx.replacement_current;child.blocked.set(cx.blocked.get());
   if matches!(cx.cancel,StepCancelReference::Observed(_)){child.observe_original_cancellation()?;}
   child.payload_page_granted=payload_page_granted;child.stage=stage;
   let identity=OriginalRetainedLoanIdentity::capture(&child);let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||run(&mut child)));
   let matched_before=identity.matches(&child)&&child.source_epoch==source_epoch&&child.fuel_remaining<=fuel&&matches_roots(child_parent.original.as_ref().ok_or_else(||refused("original absent"))?.get(),&child);
   let settlement=if matched_before{child.settle_receiving_scope().err()}else{None};
   let matched=matched_before&&identity.matches(&child);
   (result,settlement,matched,child.fuel_remaining,child.clock.get(),child.blocked.get(),child.payload_page_granted,child.stage,child.work_units_spent,child.reserved_return_progress,child.reserved_return_work)
  };
  let after=cx.retained_progress();*scope_refusal=settlement;*receipt_refusal=if !matched||!original.matches(cx){Some(refused("same-source decoder callback replaced its live authority"))}else{delta(before,after).err().or_else(||delta(returned_reserved_progress,after).and_then(|current|if current.fits(grant){Ok(())}else{Err(refused("same-source decoder exceeded its parent loan ceiling"))}).err())};
  if matched&&original.matches(cx){cx.fuel_remaining=remaining;cx.work_units_spent=returned_cpu;cx.reserved_return_progress=returned_reserved_progress;cx.reserved_return_work=returned_reserved_work;cx.clock.set(returned_clock);cx.blocked.set(returned_blocked);cx.payload_page_granted=returned_page;cx.stage=returned_stage;}
  let result=match result{Ok(result)=>result,Err(panic)=>std::panic::resume_unwind(panic)};
  Ok((result,before,after))
 }
}
'''
new=old[:position]+method+old[position:]
stage={'version':1,'id':'wgpu-canvas-same-turn-decoder-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{str(path):sha256(old.encode()).hexdigest()},'dependencies':{},'requires':['linked native source lifetime and panic accounting verification before activation']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
    for key,value in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),'tree/'+str(path):new.encode()}.items()):z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest())
