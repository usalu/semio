from pathlib import Path
from hashlib import sha256
from difflib import unified_diff
root=Path(__file__).resolve().parents[7]
here=Path(__file__).parent
base=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr')
targets=[
 (base/'🧵️channel/🧩️command-decode/🧾️command-owner/🦀️.rs','14eff3e8c1f78d3ec810a1828d2983f894e81da867a4c6d3394235eea9330d8d'),
 (base/'🧵️channel/🦀️.rs','f6af8dd5df837ec266f810cee0d568569ba499b4cd8ffe11271e4cb7d4de7b6c'),
 (base/'🦀️.rs','4a9677efd7e7297f9e75793297766cf20bffe8e4fa27c645646d71bff87937d0'),
 (base/'🧵️channel/🧩️command-decode/🎟️original/🧪️tests/🦀️.rs','fd3f795aa128603b73d84e357668cd3a62767aafe3818ab4664ead4ee0c33d0a'),
]
parts=[]
for path,pin in targets:
 data=(root/path).read_bytes()
 assert sha256(data).hexdigest()==pin,(str(path),sha256(data).hexdigest())
 parts.append([path,data.decode(),data.decode()])
def replace(index,old,new):
 p,a,s=parts[index]
 assert s.count(old)==1,(str(p),s.count(old))
 parts[index][2]=s.replace(old,new)
replace(0,'use std::mem::size_of;','use std::mem::size_of;\n#[path="🔗️pure-wire/🦀️.rs"]\nmod pure_wire;\npub use pure_wire::OriginalPureWireLease;')
replace(1,'pub use command_decode::{DecodedAppCommandOwner, PagedAppCommandDecodeCursor};','pub use command_decode::{DecodedAppCommandOwner, OriginalPureWireLease, PagedAppCommandDecodeCursor};')
replace(2,'ChildPackEntry, DecodedAppCommandOwner, DocumentArchiveArtifactRef,','ChildPackEntry, DecodedAppCommandOwner, OriginalPureWireLease, DocumentArchiveArtifactRef,')
parts[3][2]+=(here/'bim-pure-wire-fixture.rs').read_text()
for path,src in [(base/'🧵️channel/🧩️command-decode/🧾️command-owner/🔗️pure-wire/🦀️.rs','bim-pure-wire-primitive.rs'),(base/'🧵️channel/🧩️command-decode/🎟️original/🧪️tests/🧫️pure-wire.json','bim-pure-wire.vectors.json'),(base/'🧵️channel/🧩️command-decode/🎟️original/🧪️tests/🧫️pure-wire.schema.json','bim-pure-wire.schema.json')]:
 assert not (root/path).exists(),str(path)
 parts.append([path,'',(here/src).read_text()])
out=here/'bim-pure-wire.patch'
patch=''.join(''.join(unified_diff(a.splitlines(True),b.splitlines(True),fromfile=('a/'+str(path) if a else '/dev/null'),tofile='b/'+str(path))) for path,a,b in parts)
out.write_text(patch)
pins=['# Pure wire source pins','']+[f'- {path}: {sha256(a.encode()).hexdigest() if a else "absent"} -> {sha256(b.encode()).hexdigest()}' for path,a,b in parts]
(here/'bim-pure-wire-pins.md').write_text('\n'.join(pins)+'\n')
print(sha256(out.read_bytes()).hexdigest())
