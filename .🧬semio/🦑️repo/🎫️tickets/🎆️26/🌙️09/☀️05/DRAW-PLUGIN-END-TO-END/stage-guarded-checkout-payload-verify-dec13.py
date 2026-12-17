"""🧾 Stage checkout ingress that verifies pinned output bytes before ownership transfer."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile
import contextlib, difflib, io, json, runpy, sys

ticket = Path(__file__).parent
path = Path('🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts')
local = path.read_text()
with ZipFile(ticket/'🗑️generated/playground-pinned-generation-dec12-0909-peer.zip') as source:
    report = json.loads(source.read('manifest.json'))
    entry = report['effective'][str(path)]
    assert entry['operation'] == 'put'
    digest = entry['sha256']
    peer = source.read('peer/'+digest).decode()
    assert sha256(peer.encode()).hexdigest() == digest
output = io.StringIO()
arguments = sys.argv
try:
    sys.argv = [str(ticket/'guarded-owner-all-patch.py'),'--source']
    with contextlib.redirect_stdout(output): runpy.run_path(sys.argv[0],run_name='__main__')
finally: sys.argv = arguments
candidate = output.getvalue()
old, new = local.splitlines(keepends=True), peer.splitlines(keepends=True)
for tag,a,b,c,d in reversed(difflib.SequenceMatcher(a=old,b=new,autojunk=False).get_opcodes()):
    if tag == 'equal': continue
    before, after = ''.join(old[a:b]), ''.join(new[c:d])
    if not before:
        assert a < len(old)
        before = old[a]
        after += before
    assert before and candidate.count(before) == 1, (a,b,c,d)
    candidate = candidate.replace(before,after,1)
old_type = 'type GuardedEditV1=Readonly<{path:string;base:string|null;bytes:Uint8Array|null;executable:boolean}>;'
assert candidate.count(old_type)==1
candidate = candidate.replace(old_type,'type GuardedEditV1=Readonly<{path:string;base:string|null;after:string|null;bytes:Uint8Array|null;executable:boolean}>;',1)
old_copy = '  return Object.freeze({...write,bytes:write.bytes===null?null:Uint8Array.from(write.bytes)});'
new_copy = '''  const bytes=write.bytes===null?null:Uint8Array.from(write.bytes);
  if(bytes===null?write.after!==null:(!/^[a-f0-9]{64}$/u.test(write.after??"")||sha256Of(bytes)!==write.after))throw Error("Guarded output digest mismatch: "+write.path);
  return Object.freeze({...write,bytes});'''
assert candidate.count(old_copy)==1
candidate = candidate.replace(old_copy,new_copy,1)
if '--test-source' in sys.argv:
    (ticket/'🗑️generated/gcv.ts').write_text(candidate)
elif '--source' in sys.argv:
    sys.stdout.write(candidate)
else:
    output=ticket/'guarded-checkout-payload-verify-dec13.patch'
    output.write_text(''.join(difflib.unified_diff(peer.splitlines(True),candidate.splitlines(True),fromfile='a/'+str(path),tofile='b/'+str(path))))
    print('coordinator base',digest,'candidate',sha256(candidate.encode()).hexdigest())
