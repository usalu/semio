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

g=t/"🗑️generated"
name="wgpu-canvas-mounted-painter-payload-dec13"
peer_name=name+"-peer"
def digest(data): return sha256(data).hexdigest()
folded=g/"canvas-painter-folded-schema-peer-dec13.zip"
with ZipFile(folded) as z:
    capture=json.loads(z.read("manifest.json"))
    schema_path,=capture["entries"]
    schema_sha=capture["entries"][schema_path]["sha256"]
    schema=z.read("peer/"+schema_sha)
    assert digest(schema)==schema_sha and b"fn folded_layers_json(" in schema
with ZipFile(g/(name+".zip")) as z, ZipFile(g/(peer_name+".zip")) as peer:
    stage=json.loads(z.read("stage.json"))
    capture=json.loads(peer.read("manifest.json"))
    assert not capture["matches"]
    assert capture["live"]==stage["bases"]
    sources={}
    peer_bases={}
    for p,local in stage["bases"].items():
        peer_sha=capture["entries"][p]["sha256"]
        peer_src=peer.read("peer/"+peer_sha)
        assert digest(peer_src)==peer_sha
        peer_bases[p]=peer_sha
        source=z.read("tree/"+p)
        if local!=peer_sha:
            assert "shape-fills-and-render/" in p
            old=b"    let layers: Vec<CanvasLayer> = serde_json::from_str(&canvas.layers_json).unwrap_or_default();"
            new=b"    let layers: Vec<CanvasLayer> = serde_json::from_str(&canvas.folded_layers_json()).unwrap_or_default();"
            current=Path(p).read_bytes()
            assert digest(current)==local and current.count(old)==1 and current.replace(old,new,1)==peer_src
            assert source.count(old)==1
            source=source.replace(old,new,1)
        sources[p]=source
coordinator=name+"-coordinator"
with ZipFile(g/(coordinator+".zip"),"w",ZIP_DEFLATED) as z:
    z.writestr("stage.json",json.dumps(dict(version=1,id=coordinator,lane="agent",title="Preserve Coordinator Canvas Lane Folding Through Mounted Payload",
        bases=peer_bases,localGuards=stage["bases"],prerequisites={schema_path:schema_sha},dependencies=[name]),ensure_ascii=False,indent=2))
    for p,src in sources.items():
        z.writestr("tree/"+p,src)
print(len(sources),capture["eventCount"],digest((g/(coordinator+".zip")).read_bytes()))
