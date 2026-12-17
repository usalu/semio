"""♻️ Stage a narrow funded scene pointer owner cursor without routing it."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json
p=Path(__file__).parent; g=p/"🗑️generated"; parent=g/"wgpu-mounted-canvas-scene-pan-admission-candidate-dec13.zip"
assert sha256(parent.read_bytes()).hexdigest()=="bf96473b098c049c5cca6bce147d8209be9133890c6ed84f9d0629ac62e4b49c"
z=ZipFile(parent); manifest=json.loads(z.read("stage.json"))
base="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔎️ui-engine-dump/"
root=base+"🦀️.rs"; cargo=base+"📦️packages/🦀️rust/Cargo.toml"; module=base+"♻️pointer-owner/🦀️.rs"
assert not Path(module).exists() and "tree/"+module not in z.namelist()
def source(path): return z.read("tree/"+path) if "tree/"+path in z.namelist() else Path(path).read_bytes()
old={path:source(path) for path in (root,cargo)}
def rep(s,a,b): assert s.count(a)==1; return s.replace(a,b)
r=old[root].decode(); r=rep(r,"extern crate semio_renderer_wgpu_contracts as element_contracts;","extern crate semio_renderer_wgpu_contracts as element_contracts;\n\n#[path = \"♻️pointer-owner/🦀️.rs\"]\npub mod scene_pointer_retirement;")
c=old[cargo].decode(); c=rep(c,"semio-framework-job = { workspace = true }","semio-framework-job = { workspace = true }\nsemio-framework-value = { path = \"../../../../../../../../../../🔨️modules/🌱️value/📦️packages/🦀️rust\" }")
outputs={root:r.encode(),cargo:c.encode(),module:(p/"scene-pointer-owner-retirement-dec13.rs").read_bytes()}
assert all(len(path.encode("utf-16-le"))//2<=256 for path in outputs)
index={"version":1,"id":"scene-pointer-owner-retirement-dec13","lane":"agent","parent":{"name":parent.name,"sha256":sha256(parent.read_bytes()).hexdigest()},"bases":{**{path:manifest.get("bases",{}).get(path,sha256(old[path]).hexdigest()) for path in old},module:None},"dependencies":{path:sha256(old[path]).hexdigest() for path in old if path in manifest.get("outputs",{})},"requires":["paid held-slot takeover", "replay-safe original receipt settlement", "wake and bounded owner close", "full native typecheck"]}
out=g/"scene-pointer-owner-retirement-dec13.zip"
with ZipFile(out,"w",compression=ZIP_DEFLATED) as a:
 a.writestr("stage.json",json.dumps(index,ensure_ascii=False,sort_keys=True)); [a.writestr("tree/"+path,data) for path,data in outputs.items()]
print(out.name,sha256(out.read_bytes()).hexdigest())
