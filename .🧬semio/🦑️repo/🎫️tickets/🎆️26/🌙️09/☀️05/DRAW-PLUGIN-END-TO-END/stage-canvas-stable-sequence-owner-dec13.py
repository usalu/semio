"""📦 Stage the paid stationary Canvas sequence owner over the guarded composition."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
parent=ticket/"🗑️generated/wgpu-mounted-canvas-preparation-packed-dec13.zip"
assert sha256(parent.read_bytes()).hexdigest()=="b3636f4a8f38c78e2ab29258b8e6f773d52abab0a181b5fa886aec5104f6e6ae"
with ZipFile(parent) as z:
 manifest=json.loads(z.read("stage.json"))
 path,=[n[5:] for n in z.namelist() if n.startswith("tree/") and n.endswith("🧺️typed-layers/🧷️native/🦀️.rs")]
 before=z.read("tree/"+path)
assert sha256(before).hexdigest()=="526d3b97ff134225d205fb8d6a4ce66c1644b5e20c9f8adcf3772e0ec946e1cf"
assert before==(ticket/"canvas-paired-native-producer-dec13.rs").read_bytes()
owner=(ticket/"canvas-stable-sequence-owner-dec13.rs").read_bytes()
assert sha256(owner).hexdigest()=="a01e1ff1d044c521cc7ffbf53fd398d89e67aca17a72e30f8e21ec40b647db69"
stage={"version":1,"id":"wgpu-canvas-stable-sequence-owner-dec13","lane":"agent","bases":{path:manifest["bases"][path]},"dependencies":{path:sha256(before).hexdigest()},"parent":{"name":parent.name,"sha256":sha256(parent.read_bytes()).hexdigest()},"requires":["original scene-content witness and mounted producer adoption"]}
entries={"stage.json":json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),"tree/"+path:before+owner}
out=ticket/"🗑️generated/wgpu-canvas-stable-sequence-owner-dec13.zip"
with ZipFile(out,"w") as z:
 for name,value in sorted(entries.items()):z.writestr(ZipInfo(name),value,compress_type=ZIP_DEFLATED)
with ZipFile(out) as z:assert z.testzip() is None
print("stage",sha256(out.read_bytes()).hexdigest(),"source",sha256(before+owner).hexdigest())
