from pathlib import Path
from difflib import unified_diff
root=Path.cwd()
base=Path('🧰️framework/🔨️modules/🌱️value/🛬️decode')
protocol=base/'🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs'
field=base/'🧳️owned/🪡️field/🦀️.rs'
test=base/'🏭️construction/📦️effect/🧪️tests/retained-outcome.rs'
def once(s,a,b):
 if s.count(a)!=1: raise RuntimeError('source drift: '+a[:120])
 return s.replace(a,b,1)
def edit_protocol(s):
 s=once(s,' pub effect:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffect<E>,',' effect:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffect<E>,')
 anchor=' /// 🪪️ Reports a paid, issuer-bound fresh request.'
 addition=''' /// 🔎️ Borrows the child frame without lending mutation authority.
 pub fn effect_ref(&self)->&semio_framework_value_native_decoding::native_decoding::NativeReceivingEffect<E>{&self.effect}
 /// 🪢️ Runs one existing frame operation under the child's exclusive borrow.
 pub fn with_effect<R>(&mut self,operation:impl FnOnce(&mut semio_framework_value_native_decoding::native_decoding::NativeReceivingEffect<E>)->R)->R{operation(&mut self.effect)}
'''
 return once(s,anchor,addition+anchor)
def edit_field(s):
 s=s.replace('self.action.effect.', 'self.action.effect_ref().')
 a='drop(self.action.effect_ref().transfer_into(&mut self.local_outcome,&mut child,inner)?);'
 b='let outcome=&mut self.local_outcome;drop(self.action.with_effect(|frame|frame.transfer_into(outcome,&mut child,inner))?);'
 return once(s,a,b)
def edit_test(s):
 s=s.replace('child.effect.transfer_demand()', 'child.effect_ref().transfer_demand()').replace('child.effect.transfer_ready()', 'child.effect_ref().transfer_ready()').replace('child.effect.has_no_retained_custody()', 'child.effect_ref().has_no_retained_custody()').replace('child.effect.is_pristine()', 'child.effect_ref().is_pristine()').replace('child.effect.started_semantic_witness(native)', 'child.effect_ref().started_semantic_witness(native)')
 s=once(s,'native.receive_original_effect_retained(demand,1,&mut child.effect,&mut counter,&mut context)','child.with_effect(|frame|native.receive_original_effect_retained(demand,1,frame,&mut counter,&mut context))')
 s=once(s,'step(&mut foreign,&mut control,&mut child.effect,&mut outcome,&mut foreign_meta,&mut foreign_transfer,demand,1)','child.with_effect(|frame|step(&mut foreign,&mut control,frame,&mut outcome,&mut foreign_meta,&mut foreign_transfer,demand,1))')
 s=once(s,'step(&mut bank,&mut control,&mut child.effect,&mut outcome,&mut meta,&mut transfer,demand,1)','child.with_effect(|frame|step(&mut bank,&mut control,frame,&mut outcome,&mut meta,&mut transfer,demand,1))')
 s=once(s,'child.effect.bind_original(native)','child.with_effect(|frame|frame.bind_original(native))')
 s=once(s,'step(&mut bank,&mut control,&mut child.effect,&mut output,&mut meta,&mut transfer,transfer_demand,1)','child.with_effect(|frame|step(&mut bank,&mut control,frame,&mut output,&mut meta,&mut transfer,transfer_demand,1))')
 if 'child.effect.' in s or '&mut child.effect' in s: raise RuntimeError('unmigrated direct effect')
 return s
out=[]
for path,edit in [(protocol,edit_protocol),(field,edit_field),(test,edit_test)]:
 old=(root/path).read_text();new=edit(old)
 out.extend(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path)))
(root/Path(__file__).parent/'child-effect-encapsulation.patch').write_text(''.join(out))
print('Prepared three-file patch; no live source changed.')
