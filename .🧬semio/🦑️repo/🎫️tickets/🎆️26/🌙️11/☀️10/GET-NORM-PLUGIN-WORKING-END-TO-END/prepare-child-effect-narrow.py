from pathlib import Path
from difflib import unified_diff
root=Path.cwd()
base=Path('🧰️framework/🔨️modules/🌱️value/🛬️decode')
protocol=base/'🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs'
manifest=base/'🧳️owned/🧬️protocol/📦️packages/🦀️rust/Cargo.toml'
field=base/'🧳️owned/🪡️field/🦀️.rs'
test=base/'🏭️construction/📦️effect/🧪️tests/retained-outcome.rs'
testmanifest=base/'🧪️tests/📦️packages/🦀️rust/Cargo.toml'
def once(s,a,b):
 if s.count(a)!=1: raise RuntimeError('source drift: '+a[:120])
 return s.replace(a,b,1)
def edit_protocol(s):
 s=once(s,' pub effect:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffect<E>,',' effect:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffect<E>,')
 anchor=' /// 🪪️ Reports a paid, issuer-bound fresh request.'
 addition=''' /// 🔎️ Observes the child frame without lending mutation authority.
 pub fn frame_transfer_ready(&self)->bool{self.effect.transfer_ready()}
 /// 🔎️ Observes whether the child frame retains original custody.
 pub fn frame_no_custody(&self)->bool{self.effect.has_no_retained_custody()}
 /// 📐️ Quotes transfer of this child's original ready outcome.
 pub fn frame_transfer_demand(&self)->Result<RetirementDemand,ValueError>{self.effect.transfer_demand()}
 /// ⛽️ Quotes the Work to transfer this child's original ready outcome.
 pub fn frame_transfer_work_demand(&self)->u64{self.effect.transfer_work_demand()}
 /// 📤️ Transfers only this child's original outcome under the existing paid effect.
 pub fn transfer_frame_into<'reply,F:From<ValueError>>(&mut self,output:&mut Option<semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectOutcome<E>>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,F>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,F>,ValueError>{self.effect.transfer_into(output,effect,reply)}
 /// 🧪️ Lends the frame only to the explicitly enabled native issuer fixture.
 #[cfg(feature="issuer-fixture")]
 #[doc(hidden)]
 pub fn fixture_frame_mut(&mut self)->&mut semio_framework_value_native_decoding::native_decoding::NativeReceivingEffect<E>{&mut self.effect}
'''
 return once(s,anchor,addition+anchor)
def edit_manifest(s):
 return once(s,'[dependencies]','[features]\nissuer-fixture = []\n\n[dependencies]')
def edit_field(s):
 s=s.replace('self.action.effect.transfer_ready()', 'self.action.frame_transfer_ready()').replace('self.action.effect.has_no_retained_custody()', 'self.action.frame_no_custody()').replace('self.action.effect.transfer_demand()', 'self.action.frame_transfer_demand()').replace('self.action.effect.transfer_work_demand()', 'self.action.frame_transfer_work_demand()').replace('self.action.effect.transfer_into(', 'self.action.transfer_frame_into(')
 if 'self.action.effect' in s: raise RuntimeError('unmigrated field effect')
 return s
def edit_test(s):
 s=s.replace('&mut child.effect','child.fixture_frame_mut()').replace('child.effect.transfer_ready()', 'child.frame_transfer_ready()').replace('child.effect.transfer_demand()', 'child.frame_transfer_demand()').replace('child.effect.has_no_retained_custody()', 'child.frame_no_custody()').replace('child.effect.is_pristine()', 'child.fixture_frame_mut().is_pristine()').replace('child.effect.bind_original(native)', 'child.fixture_frame_mut().bind_original(native)').replace('child.effect.started_semantic_witness(native)', 'child.fixture_frame_mut().started_semantic_witness(native)')
 if 'child.effect' in s: raise RuntimeError('unmigrated test effect')
 return s
def edit_testmanifest(s):
 a='semio-framework-value-native-receiver-protocol = { path = "../../../🧳️owned/🧬️protocol/📦️packages/🦀️rust" }'
 return once(s,a,a[:-2]+', features = ["issuer-fixture"] }')
out=[]
for path,edit in [(protocol,edit_protocol),(manifest,edit_manifest),(field,edit_field),(test,edit_test),(testmanifest,edit_testmanifest)]:
 old=(root/path).read_text();new=edit(old)
 out.extend(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path)))
(root/Path(__file__).parent/'child-effect-encapsulation-narrow.patch').write_text(''.join(out))
print('Prepared five-file narrow patch; no live source changed.')
