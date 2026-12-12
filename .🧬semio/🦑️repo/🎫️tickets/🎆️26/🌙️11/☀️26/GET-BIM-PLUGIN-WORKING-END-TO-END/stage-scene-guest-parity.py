from pathlib import Path
from difflib import unified_diff
import hashlib

base='🧰️framework/🛍️products/💻️os/🔨️modules/'
cases=[
 ('♾️infinite/🌍️world/🌉️bridge/🎞️scene-bridge/🦀️.rs','c574c82bcd5d383ea43fe1312335eb9899f3a54f5641dea8be9f81d5b232d5bb',[(name,'#[derive(semio_framework_value_derive::RetireOwned)]\npub struct '+name,'#[derive(semio_framework_value_derive::RetireOwned)]\n#[value('+attrs+')]\npub struct '+name) for name,attrs in [('World3dSceneComponentSource','deny_unknown_fields'),('World3dSceneInstanceEntry','rename_all="camelCase"'),('World3dSceneCameraRecord','rename_all="camelCase"')]]),
 ('🔌️plugin/🧬️guest-contract/🦀️.rs','5c0e359182c289be5c02f1a0c1c2c2c508ee09554245f96fc9e585f32bb64e87',[('JobStep','#[value(tag = "kind", rename_all = "camelCase")]\npub enum JobStep','#[value(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]\npub enum JobStep')]),
 ('🔌️plugin/🧬️schema/🔁️persistent-local/🦀️.rs','0fbabe0bd05a3588b8337223bb880f57ee4f3efa886413042a7ad67d0474ac35',[('JobStep','#[value(tag = "kind", rename_all = "camelCase")]\n    pub enum JobStep','#[value(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]\n    pub enum JobStep')]),
]
parts=[]
for path,digest,edits in cases:
 path=base+path
 data=Path(path).read_bytes()
 assert hashlib.sha256(data).hexdigest()==digest
 original=data.decode(); updated=original
 for name,old,new in edits:
  assert updated.count(old)==1,name
  updated=updated.replace(old,new,1)
 parts.extend(unified_diff(original.splitlines(keepends=True),updated.splitlines(keepends=True),fromfile='a/'+path,tofile='b/'+path))
Path(__file__).with_name('scene-guest-parity-staged.patch').write_text(''.join(parts))
print('staged 5 named type annotations with exact-source custody')
