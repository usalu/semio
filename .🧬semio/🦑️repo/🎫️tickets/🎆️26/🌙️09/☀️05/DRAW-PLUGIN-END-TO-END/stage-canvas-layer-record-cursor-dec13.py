from pathlib import Path
import re
r=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine")
i=r/"🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu"
s=r/"🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging"
w=r/"🎯️targets/🧊️wgpu/🧊️renderer"
t=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END")
def dump(p,regex,margin=4):
 a=p.read_text().splitlines(); ns=[n for n,l in enumerate(a) if re.search(regex,l)]; print(p.relative_to(r) if p.is_relative_to(r) else p)
 last=-1
 for n in ns:
  start=max(last,n-margin,0); end=min(n+margin+1,len(a)); print("\n".join(f"{j+1}: {a[j]}" for j in range(start,end))); last=end

from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json
import tomllib

g=t/"🗑️generated"
name="wgpu-canvas-layer-record-cursor-dec13"
engine=r/"🎯️targets/🧊️wgpu/🖱️ui-engine"
root=engine/"🦀️.rs"
package=engine/"📦️packages/🦀️rust/Cargo.toml"
owner=i/"🧮️canvas-layer-records/🦀️.rs"
assert not owner.exists()
lock=Path("Cargo.lock")
sources={}
bases={}
for p in (root,package,lock):
    raw=p.read_bytes()
    bases[str(p)]=sha256(raw).hexdigest()
    sources[str(p)]=raw.decode()
peer_lock_guard="9afb82dde81029ed23b8a890e61b3eb081975be60333aeb55dd84d595225d983"
with ZipFile(g/"wgpu-canvas-layer-record-cursor-lock-dec13-peer.zip") as peer:
    peer_lock=peer.read("peer/"+peer_lock_guard)
assert sha256(peer_lock).hexdigest()==peer_lock_guard
bases[str(lock)]=peer_lock_guard
sources[str(lock)]=peer_lock.decode()
anchor='#[path = "../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📄️retained-document-consumer/🦀️.rs"]'
assert sources[str(root)].count(anchor)==1
sources[str(root)]=sources[str(root)].replace(anchor,'#[path = "../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧮️canvas-layer-records/🦀️.rs"]\npub mod canvas_layer_records;\n\n'+anchor)
src=sources[str(package)]
anchor="semio-framework-job = { workspace = true }"
assert src.count(anchor)==1 and "semio-framework-value =" not in src
sources[str(package)]=src.replace(anchor,anchor+"\nsemio-framework-value = { workspace = true }")
lock_source=sources[str(lock)]
package_head='[[package]]\nname = "semio-renderer-wgpu-ui-engine"\n'
assert lock_source.count(package_head)==1
head,tail=lock_source.split(package_head)
entry,remaining=tail.split('[[package]]',1)
anchor=' "semio-framework-pack-json",\n'
assert entry.count(anchor)==1 and '"semio-framework-value"' not in entry
lock_source=head+package_head+entry.replace(anchor,anchor+' "semio-framework-value",\n',1)+'[[package]]'+remaining
lock_data=tomllib.loads(lock_source)
assert sum(p['name']=='semio-framework-value' for p in lock_data['package'])==1
assert 'semio-framework-value' in next(p for p in lock_data['package'] if p['name']=='semio-renderer-wgpu-ui-engine')['dependencies']
sources[str(lock)]=lock_source
bases[str(owner)]=None
sources[str(owner)]=t.joinpath("canvas-record-span-cursor-dec13.rs").read_text()
with ZipFile(g/(name+".zip"),"w",ZIP_DEFLATED) as z:
    z.writestr("stage.json",json.dumps(dict(version=1,id=name,lane="agent",title="Locate Original Canvas Records Under a Bounded Turn",bases=bases),ensure_ascii=False,indent=2))
    for p,src in sources.items():
        z.writestr("tree/"+p,src)
(g/(name+"-scope.json")).write_text(json.dumps(dict(snapshot="1797043018788-000000-g1-server",paths=bases),ensure_ascii=False))
print(sha256((g/(name+".zip")).read_bytes()).hexdigest())
