from pathlib import Path
from difflib import unified_diff

ticket = Path(__file__).parent
receipt_path = ticket / 'draw-reserved-native-receipt.rs'
flow_path = ticket / 'draw-reserved-blob-flow.rs'
receipt = receipt_path.read_text()
flow = flow_path.read_text()
old = 'cx.consume_retained(step.progress())?;Ok(!receiver.is_pending())'
new = 'cx.consume_retained(step.progress())?;Ok(matches!(step,semio_framework_value::RetainedCloneStep::Complete(_)))'
assert receipt.count(old) == 1
receipt_new = receipt.replace(old, new)
old_demand = 'std::mem::size_of::<Option<semio_framework_value::retained_clone::OriginalSourceTurnIssuerIdentity>>()'
new_demand = old_demand + '.max(std::mem::size_of::<Option<semio_plugin::reserved_blob_pages::exchange::Cancel<semio_plugin::reserved_blob_pages::RequestCancellationIdentity>>>())'
assert receipt_new.count(old_demand) == 1
receipt_new = receipt_new.replace(old_demand, new_demand)
anchor = ' pub fn receiver_demand(&self,body:usize)'
assert receipt_new.count(anchor) == 1
method = ''' pub fn mark_cancel(&self,port:&ReservedBlobPageExchange,dispatch:&VerifiedDispatch,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{\n  let receiver=self.receiver.as_ref().ok_or_else(||ValueError::invariant("cancelled page receiver is absent"))?;\n  let grant=cx.retained_grant();if cx.retirement_should_yield()||cx.fuel_remaining()==0{return Ok(())}\n  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|receiver.cancellation_identity(effect))? else{return Ok(())};\n  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let Some((identity,progress))=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))? else{return Ok(())};cx.consume_retained(progress)?;\n  let grant=cx.retained_grant();let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|port.mark_cancel(self.scope,identity,dispatch,effect).result)? else{return Ok(())};\n  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;Ok(())\n }\n'''
receipt_new = receipt_new.replace(anchor, method + anchor)
receipt_new = receipt_new.replace('let receiver=self.receiver.as_ref().ok_or_else(||ValueError::invariant("cancelled page receiver is absent"))?;\n  let grant=cx.retained_grant();if cx.retirement_should_yield()', 'let receiver=self.receiver.as_ref().ok_or_else(||ValueError::invariant("cancelled page receiver is absent"))?;\n  if receiver.cancellation_requested()!=Some(true){return Ok(())}\n  let grant=cx.retained_grant();if cx.retirement_should_yield()')
receipt_new = receipt_new.replace(anchor, ' pub fn cancellation_requested(&self)->Option<bool>{self.receiver.as_ref()?.cancellation_requested()}\n' + anchor)
old_flow = 'if receipt.receiver_is_pending(){receipt.request_cancel(cx)?;}else if !receipt.receiver_is_empty(){receipt.close_receiver(cx)?;}else{receipt.abandon(port,&dispatch,cx)?;}'
new_flow = 'if receipt.receiver_is_pending(){match port.cancel_marked(receipt.scope()){None|Some(true)=>return Ok(false),Some(false)=>{}}if receipt.request_cancel(cx)?{receipt.mark_cancel(port,&dispatch,cx)?;}}else if !receipt.receiver_is_empty(){match receipt.cancellation_requested(){None=>return Ok(false),Some(true)=>match port.cancel_marked(receipt.scope()){None=>return Ok(false),Some(false)=>{receipt.mark_cancel(port,&dispatch,cx)?;return Ok(false)},Some(true)=>{}},Some(false)=>{}}if !port.cancel_drained(receipt.scope()){return Ok(false)}receipt.close_receiver(cx)?;}else{receipt.abandon(port,&dispatch,cx)?;}'
assert flow.count(old_flow) == 1
flow_new = flow.replace(old_flow, new_flow)
old_abandon = 'return Ok(copy(std::mem::size_of::<PageScope>()))'
new_abandon = 'return Ok(copy(std::mem::size_of::<PageScope>()+std::mem::size_of::<Option<semio_plugin::reserved_blob_pages::exchange::Cancel<semio_plugin::reserved_blob_pages::RequestCancellationIdentity>>>()))'
assert flow_new.count(old_abandon) == 1
flow_new = flow_new.replace(old_abandon, new_abandon)
output = ''
for path, before, after in [(receipt_path, receipt, receipt_new), (flow_path, flow, flow_new)]:
    output += ''.join(unified_diff(before.splitlines(True), after.splitlines(True), fromfile='a/'+str(path), tofile='b/'+str(path)))
(ticket / 'draw-cancel-marker.DRAFT.patch').write_text(output)
