from pathlib import Path
from difflib import unified_diff
import hashlib

base = '🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/'
cases = [
 ('💼️job/🖥️execution/🦀️.rs','22c6ac26aa439c245e7b0326f86bfe9fa900cc1292d0006e9aa4b5b3cfc0b05d', [('OriginalGuestExecutionBudget','#[value(rename_all="camelCase",crate="::semio_framework_value")]','#[value(rename_all="camelCase",crate="::semio_framework_value",deny_unknown_fields)]'),('OriginalGuestExecutionReceipt','#[value(rename_all="camelCase",crate="::semio_framework_value")]','#[value(rename_all="camelCase",crate="::semio_framework_value",deny_unknown_fields)]')]),
 ('💼️job/🤝️provider/🦀️.rs','5bd34c926290dcfd70f50bd6164f750ddccb9591dbf2ae00e66be57ac44f2453', [('OriginalJobOutcome','#[value(rename_all="camelCase")]','#[value(rename_all="camelCase",deny_unknown_fields)]'),('OriginalJobOutputChunk','#[value(rename_all="camelCase")]','#[value(rename_all="camelCase",deny_unknown_fields)]')]),
 ('🎟️context/📥️input/🦀️.rs','e279f3ff5e6b37ad60f09680ac12c85815420b315126435f104bbe3606eb3726', [('OriginalActorInputDisposition','#[value(crate="::semio_framework_value")]','#[value(crate="::semio_framework_value",rename_all="camelCase")]'),('OriginalActorInputAdmissionReply','#[value(crate="::semio_framework_value")]','#[value(crate="::semio_framework_value",rename_all="camelCase",deny_unknown_fields)]')]),
]
parts=[]
for path,digest,edits in cases:
 path=base+path
 data=Path(path).read_bytes()
 assert hashlib.sha256(data).hexdigest()==digest
 original=data.decode(); updated=original
 for name,old,new in edits:
  for kind in ('struct','enum'):
   target=old+'\npub '+kind+' '+name
   if target in updated:
    assert updated.count(target)==1
    updated=updated.replace(target,new+'\npub '+kind+' '+name,1)
    break
  else: raise AssertionError(name)
 parts.extend(unified_diff(original.splitlines(keepends=True),updated.splitlines(keepends=True),fromfile='a/'+path,tofile='b/'+path))
Path(__file__).with_name('actor-codec-parity-staged.patch').write_text(''.join(parts))
print('staged 6 named type attributes with exact-source custody')
