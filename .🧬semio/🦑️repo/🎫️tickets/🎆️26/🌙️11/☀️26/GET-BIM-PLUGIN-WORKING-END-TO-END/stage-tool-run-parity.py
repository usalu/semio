from pathlib import Path
from difflib import unified_diff
import hashlib
path='🧰️framework/🔨️modules/⏯️tool-run/📨️payload/🌊️stream/🦀️.rs'
data=Path(path).read_bytes()
assert hashlib.sha256(data).hexdigest()=='546f31b3b880a1de8071b5a63a44e722ce69a9910e37c165072319fe162f62b0'
original=data.decode()
old='#[serde(tag="kind",rename_all="camelCase",rename_all_fields="camelCase",deny_unknown_fields)]\npub enum ToolRunPayloadUpdate'
new='#[serde(tag="kind",rename_all="camelCase",rename_all_fields="camelCase",deny_unknown_fields)]\n#[value(tag="kind",rename_all="camelCase",rename_all_fields="camelCase",deny_unknown_fields)]\npub enum ToolRunPayloadUpdate'
assert original.count(old)==1
changed=original.replace(old,new,1)
Path(__file__).with_name('tool-run-parity-staged.patch').write_text(''.join(unified_diff(original.splitlines(keepends=True),changed.splitlines(keepends=True),fromfile='a/'+path,tofile='b/'+path)))
print('staged ToolRunPayloadUpdate')
