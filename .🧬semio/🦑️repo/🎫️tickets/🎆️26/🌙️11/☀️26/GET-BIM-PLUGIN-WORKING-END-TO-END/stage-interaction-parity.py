from pathlib import Path
from difflib import unified_diff
import hashlib

base='🧰️framework/🔨️modules/'
cases=[
 ('📡️replication/📡️wire/🕹️interaction/🦀️.rs','1b896e46c2d07c20add27937c22b7ba3a43f5318331a2a68305049543d190a9e',[
  ('#[serde(rename_all = "camelCase")]\npub struct HoverSpec','#[serde(rename_all = "camelCase")]\n#[value(rename_all = "camelCase")]\npub struct HoverSpec'),
  ('#[serde(rename_all = "camelCase")]\npub struct SelectionSpec','#[serde(rename_all = "camelCase")]\n#[value(rename_all = "camelCase")]\npub struct SelectionSpec'),
  ('#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]\npub enum HierarchyProvider','#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]\n#[value(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]\npub enum HierarchyProvider'),
  ('#[serde(rename_all = "camelCase")]\npub enum SelectionMethod','#[serde(rename_all = "camelCase")]\n#[value(rename_all = "camelCase")]\npub enum SelectionMethod'),
  ('#[derive(semio_framework_value::RetireOwned)]\npub struct InteractionTarget','#[derive(semio_framework_value::RetireOwned)]\n#[value(rename_all = "camelCase")]\npub struct InteractionTarget'),
  ('#[value(rename_all = "camelCase")]\n#[serde(rename_all = "camelCase", deny_unknown_fields)]\npub struct DomainSelection','#[value(rename_all = "camelCase", deny_unknown_fields)]\n#[serde(rename_all = "camelCase", deny_unknown_fields)]\npub struct DomainSelection')]),
 ('🛂️manifest/🕹️actions/🗂️action-kind-and-capability-vocabulary/🦀️.rs','527200ab070988a7b0e3bfb68c139e07c2ad3b3ed3a1df0c8f087849d151e4a1',[
  ('#[serde(transparent)]\npub struct ResourceSelector','#[serde(transparent)]\n#[value(transparent)]\npub struct ResourceSelector')]),
]
parts=[]
for path,digest,edits in cases:
 path=base+path
 data=Path(path).read_bytes()
 assert hashlib.sha256(data).hexdigest()==digest
 original=data.decode(); updated=original
 for old,new in edits:
  assert updated.count(old)==1,old
  updated=updated.replace(old,new,1)
 parts.extend(unified_diff(original.splitlines(keepends=True),updated.splitlines(keepends=True),fromfile='a/'+path,tofile='b/'+path))
Path(__file__).with_name('interaction-parity-staged.patch').write_text(''.join(parts))
print('staged 7 named type annotations with exact-source custody')
