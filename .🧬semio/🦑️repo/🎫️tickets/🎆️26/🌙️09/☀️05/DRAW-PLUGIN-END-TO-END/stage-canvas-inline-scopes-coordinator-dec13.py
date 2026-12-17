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

from zipfile import ZipFile,ZIP_DEFLATED
from hashlib import sha256
import json
from difflib import unified_diff

g=t/"🗑️generated"
name="wgpu-canvas-painter-inline-scopes-dec13"
def digest(data): return sha256(data).hexdigest()
def coordinator_source(capture):
    with ZipFile(g/(capture+".zip")) as z:
        evidence=json.loads(z.read("manifest.json"))
        paths=list(evidence["entries"])
        assert len(paths)==1 and not evidence["matches"]
        p=paths[0]; peer_hash=evidence["entries"][p]["sha256"]
        raw=z.read("peer/"+peer_hash)
        assert digest(raw)==peer_hash
        return p,peer_hash,raw.decode()
p,peer_hash,peer=coordinator_source(name+"-peer")
schema_path,schema_hash,schema=coordinator_source("canvas-painter-folded-schema-peer-dec13")
local=Path(p).read_text()
old="    let layers: Vec<CanvasLayer> = serde_json::from_str(&canvas.layers_json).unwrap_or_default();"
new="    let layers: Vec<CanvasLayer> = serde_json::from_str(&canvas.folded_layers_json()).unwrap_or_default();"
assert "fn folded_layers_json(" in schema
assert "fn folded_layers_json(" not in Path(schema_path).read_text()
assert local.count(old)==1 and local.replace(old,new,1)==peer
with ZipFile(g/(name+".zip")) as z:
    m=json.loads(z.read("stage.json"))
    assert m["bases"][p]==digest(local.encode())
    candidate=z.read("tree/"+p).decode()
assert candidate.count(old)==1
candidate=candidate.replace(old,new,1)
stage="wgpu-canvas-painter-inline-scopes-coordinator-dec13"
with ZipFile(g/(stage+".zip"),"w",ZIP_DEFLATED) as z:
    z.writestr("stage.json",json.dumps(dict(version=1,id=stage,lane="agent",title="Keep Coordinator Lane Folding With Inline Painter Scopes",
        bases={p:peer_hash},prerequisites={schema_path:schema_hash},localGuard=m["bases"][p],dependencies=[name]), ensure_ascii=False,indent=2))
    z.writestr("tree/"+p,candidate)
print(digest((g/(stage+".zip")).read_bytes()))
