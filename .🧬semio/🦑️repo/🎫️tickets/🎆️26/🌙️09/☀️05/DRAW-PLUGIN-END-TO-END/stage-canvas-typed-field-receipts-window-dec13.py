"""📏 Stage conservative field-scope Canvas parser receipts over the guarded composition."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
parent=ticket/"🗑️generated/wgpu-mounted-canvas-candidate-window-contract-dec13.zip"
assert sha256(parent.read_bytes()).hexdigest()=="dcd9ca4fa4e7ca7bb6bcc3abd40ef38da00dc7400d2d21d34012c798a7113378"
with ZipFile(parent) as z:
 manifest=json.loads(z.read("stage.json"))
 seq,=[n[5:] for n in z.namelist() if n.startswith("tree/") and n.endswith("🧺️typed-layers/🦀️.rs")]
 before=z.read("tree/"+seq)
assert sha256(before).hexdigest()=="4ecd6a950526bdaeafc2da2a60e15d9605278da510659ed7fda0380ee0f165ca"
source=(ticket/"canvas-typed-layer-sequence-dec13.rs").read_bytes()
assert before==source+(ticket/"canvas-typed-layer-status-dec13.rs").read_bytes()
after=(ticket/"canvas-typed-layer-read-receipt-dec13.rs").read_bytes()+(ticket/"canvas-typed-layer-status-dec13.rs").read_bytes()
assert source!=after and source.count(b"Phase::Count=>{\n                let overhead=size_of::<Self>();")==1 and source.count(b"Phase::Read=>{\n                let overhead=size_of::<Self>();")==1
stage={"version":1,"id":"wgpu-canvas-typed-field-receipts-window-dec13","lane":"agent","bases":{seq:manifest["bases"][seq]},"dependencies":{seq:sha256(before).hexdigest()},"parent":{"name":parent.name,"sha256":sha256(parent.read_bytes()).hexdigest()},"requires":["original scene-content witness and mounted producer adoption"]}
entries={"stage.json":json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),"tree/"+seq:after}
out=ticket/"🗑️generated/wgpu-canvas-typed-field-receipts-window-dec13.zip"
with ZipFile(out,"w") as z:
 for name,value in sorted(entries.items()):z.writestr(ZipInfo(name),value,compress_type=ZIP_DEFLATED)
with ZipFile(out) as z:assert z.testzip() is None
print("stage",sha256(out.read_bytes()).hexdigest(),"source",sha256(after).hexdigest())
