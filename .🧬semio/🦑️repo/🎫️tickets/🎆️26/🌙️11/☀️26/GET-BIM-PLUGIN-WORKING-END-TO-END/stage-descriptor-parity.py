from pathlib import Path
from difflib import unified_diff
import hashlib
cases=[
 ('🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🪪️wire-entries/🦀️.rs','b47380d0a7ed823fecee5cef11593e69df073edfedfdcf4ebbde8fae18085f47','#[derive(semio_framework_value::RetireOwned)]\npub struct AppDocumentIdentity','#[derive(semio_framework_value::RetireOwned)]\n#[value(rename_all = "camelCase", deny_unknown_fields)]\npub struct AppDocumentIdentity'),
 ('🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🎨️paint2d-scene/🦀️.rs','eb7508aae13dbe25d11fdf1b1085fa5ce18dbff0707cff722c4d3759376694b8','#[value(crate="protocol::value",rename_all="camelCase")]\npub struct Paint2dSelectionCancellation','#[value(crate="protocol::value",rename_all="camelCase",deny_unknown_fields)]\npub struct Paint2dSelectionCancellation'),
 ('🧰️framework/🔨️modules/🛂️manifest/🧮️arg-schema/📝️staging/limits.rs','bdd11898df29279319a8607ad5654f5ecdefd025089474717e968ada96c61019','#[serde(rename_all="camelCase")]\npub struct StagedFormCensus','#[serde(rename_all="camelCase")]\n#[value(rename_all="camelCase")]\npub struct StagedFormCensus'),
]
parts=[]
for path,digest,old,new in cases:
 data=Path(path).read_bytes();assert hashlib.sha256(data).hexdigest()==digest
 original=data.decode();assert original.count(old)==1
 changed=original.replace(old,new,1)
 parts.extend(unified_diff(original.splitlines(keepends=True),changed.splitlines(keepends=True),fromfile='a/'+path,tofile='b/'+path))
Path(__file__).with_name('descriptor-parity-staged.patch').write_text(''.join(parts))
print('staged 3 exact named types')
