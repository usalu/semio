import sys,shutil,pathlib
L,S=map(pathlib.Path,sys.argv[1:3])
def load(rel):
    for side in 'ab':
        p=S/side/rel;p.parent.mkdir(parents=True,exist_ok=True);shutil.copy(L/rel,p)
    return S/'b'/rel,(L/rel).read_text()
def rep(t,a,b):
    assert t.count(a)==1,(a[:80],t.count(a));return t.replace(a,b)
M='🧰️framework/🛍️products/💻️os/🔨️modules/'
D=M+'🗣️dsl/🫴️receiving/'
p,t=load(D+'🦀️.rs')
t=rep(t,'pub struct OriginalOperationReceiving<M:','/// 🧺️ The most Work one batched operation receiving turn spends under one scope.\nconst OPERATION_BATCH_WORK:u64=1<<16;\npub struct OriginalOperationReceiving<M:')
t=rep(t,' fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{\n  if self.closed','''/// ⏩️ Whether the next actions may repeat under one scope: record reading, or binding steps that move
 /// their own bytes; nested bindings, phase changes and closing stay single steps.
 fn batches(&self,body:usize,work:u64)->bool{
  if self.failed||self.closing!=0||work<RetainedRecordReceiving::action_work_ceiling(){return false}
  match self.phase{
   4=>self.record.as_ref().is_some_and(|record|!record.is_ready()),
   5=>matches!(self.binding_selection(body),Ok(Some(OwnedAdvanceSelection::Local{..}))),
   _=>false,
  }
 }
 fn batch(&mut self,source:&[u8],native:&mut NativeDecodeControl<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,OriginalReceivingPrimary>{
  let grant=effect.grant();let demand=self.demands_inner(source,body)?;
  if !funded(grant,demand){return Ok(Default::default())}
  if self.phase==4{
   let record=self.record.as_mut().ok_or_else(||ValueError::invariant("record absent"))?;
   let work=effect.remaining_work_units()?;
   return record.advance(source,native,&mut effect.nested(grant_child(grant)),work).result;
  }
  let mut total=RetainedCloneProgress::default();
  loop{
   let left=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes.saturating_sub(total.copied_bytes),maximum_capacity_bytes:grant.maximum_capacity_bytes.saturating_sub(total.retained_capacity_bytes),maximum_release_bytes:grant.maximum_release_bytes.saturating_sub(total.released_bytes),..grant};
   let remaining=effect.remaining_work_units()?;
   let binding=self.binding.as_mut().ok_or_else(||ValueError::invariant("binding absent"))?;
   if binding.is_ready(){break}
   let OwnedAdvanceSelection::Local{work}=binding.select_advance(&self.generic.value,body,remaining)? else{break};
   let mut next=binding.demands(&self.generic.value,body)?;next.depth+=2;
   if work>remaining||!funded(left,next){break}
   let step=unpoll(binding.advance_local(&mut self.generic.value,body,&mut effect.nested_within(grant_child(left),remaining))).result?;
   if step==RetainedCloneProgress::default(){break}
   total=RetainedCloneProgress{copied_items:1,..total.checked_add(step)?};
   if effect.actual().is_some(){break}
  }
  Ok(total)
 }
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.closed''')
t=rep(t,' fn step_in(&mut self,source:&[u8],native:&mut NativeDecodeControl<\'_>,body:usize,effect:&mut RetainedAllocationEffect<\'_>)->RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary>{self.step_inner(source,native,body,effect)}\n',
''' fn step_in(&mut self,source:&[u8],native:&mut NativeDecodeControl<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary>{self.step_inner(source,native,body,effect)}
 fn step_batched(&mut self,source:&[u8],native:&mut NativeDecodeControl<'_>,body:usize,grant:RetainedCloneGrant,maximum_work_units:u64)->RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary>{
  if !self.batches(body,maximum_work_units){return self.step(source,native,body,grant)}
  match native.with_effect(grant,maximum_work_units.min(OPERATION_BATCH_WORK),|control,effect|{let result=self.batch(source,control,body,effect);if result.is_err(){self.failed=true}RetainedWorkOutcome{result,work:effect.performed_work()}}){
   Ok(Some(turn))=>turn,
   Ok(None)=>RetainedWorkOutcome{result:Ok(Default::default()),work:0},
   Err(error)=>RetainedWorkOutcome{result:Err(error.into()),work:0},
  }
 }
''')
p.write_text(t)
B='🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🦀️.rs'
p,t=load(B)
i=t.index("    /// 🧺️ One step under the whole Work the caller offers");j=t.index('    fn domain_failure(&self)',i)
line=t[i:j]
head=line[line.index('    fn step_batched('):]
sig=head[:head.index('{self.step(source,native,body,grant)}')].replace('_maximum_work_units:u64','maximum_work_units:u64')
t=t[:i]+'    /// 🧺️ One step under the whole Work the caller offers. A batching cursor repeats bounded actions inside\n    /// it; a cursor that cannot says so by forwarding to [`Self::step`]. There is no default, so a cursor\n    /// that moves one value per call is a visible choice and never an omission.\n'+sig+';\n'+t[j:]
p.write_text(t)
single=" /// 🐢️ This cursor does not batch: one call performs one step.\n fn step_batched(&mut self,source:&[u8],native:&mut NativeDecodeControl<'_>,body:usize,grant:RetainedCloneGrant,_:u64)->RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary>{self.step(source,native,body,grant)}\n"
for rel,anchor in [(D+'🧾️decoded/🦀️.rs'," fn step_in(&mut self,source:&[u8],_native:&mut NativeDecodeControl<'_>,body:usize,effect"),(M+'🌉️mcp/🏠️workspace/🔬️probe-document/📥️receiving/🦀️.rs'," fn step_in(&mut self,source:&[u8],native:&mut NativeDecodeControl<'_>,body:usize,effect")]:
    p,t=load(rel);i=t.index(anchor);i=t.rfind('\n',0,i)+1
    assert t.count(anchor)==1;p.write_text(t[:i]+single+t[i:])
rel=M+'🏪️store/📬️command/🛬️receiving/🧪️tests/🦀️.rs'
p,t=load(rel);i=t.index('impl protocol::OpBinaryReceivingCursor<OriginalMutation> for');k=t.index('fn step_in(',i);k=t.rfind('\n',0,k)+1
p.write_text(t[:k]+single.replace('OriginalReceivingPrimary>','semio_framework_value_native_owned::OriginalReceivingPrimary>').replace('->RetainedWorkOutcome<','->semio_framework_value::RetainedWorkOutcome<')+t[k:])
