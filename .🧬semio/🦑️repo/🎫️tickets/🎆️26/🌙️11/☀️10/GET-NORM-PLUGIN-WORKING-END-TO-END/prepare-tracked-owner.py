from pathlib import Path
from difflib import unified_diff
root=Path.cwd()
ticket=Path(__file__).parent
protocol=Path('🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs')
module=protocol.with_name('🧭️tracked.rs')
tests=Path('🧰️framework/🔨️modules/🌱️value/🛬️decode/🏭️construction/📦️effect/🧪️tests/retained-outcome.rs')
def diff(path,old,new): return ''.join(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path)))
original=(root/protocol).read_text()
anchor='pub use semio_framework_value_control_contract::*;\n'
assert original.count(anchor)==1
new=original.replace(anchor,anchor+'#[path = "🧭️tracked.rs"] mod tracked;\npub use tracked::NativeTrackedReceiving;\n',1)
if (root/module).exists(): raise RuntimeError('tracked module already exists')
fixture=(ticket/'tracked-owner-issuer-draft.txt').read_text()
test_original=(root/tests).read_text()
patch=diff(protocol,original,new)+diff(module,'',(ticket/'tracked-owner-draft.txt').read_text())+diff(tests,test_original,test_original+'\n'+fixture)
(ticket/'tracked-owner-first-stage.patch').write_text(patch)
print('Prepared offline actor and issuer setup; no live source changed.')
