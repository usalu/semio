"""🧷 Stage the actual source-bound native sequence producer against the guarded composition."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
parent=ticket/"🗑️generated/wgpu-mounted-canvas-raster-sequence-composed-dec13.zip"
assert sha256(parent.read_bytes()).hexdigest()=="c21b6ad0101fe9c093dbe21220a0d740e8d4e87c65bc9c988e953d13f2460f72"
with ZipFile(parent) as z:
 manifest=json.loads(z.read("stage.json"))
 root,=[n[5:] for n in z.namelist() if n.startswith("tree/") and n.endswith("🖱️ui-engine/🦀️.rs")]
 typed,=[n[5:] for n in z.namelist() if n.startswith("tree/") and n.endswith("🧺️typed-layers/🦀️.rs")]
 before_root=z.read("tree/"+root)
 before_typed=z.read("tree/"+typed)
assert sha256(before_root).hexdigest()=="9adad1ca28ee01a2902a2568e3bf3262992b623f514f02786e893c74aa724954"
assert sha256(before_typed).hexdigest()=="b42992d8e916210ae2189b67a2655e704fa037abaf07866801908fb3c228993a"
assert before_typed==(ticket/"canvas-typed-layer-sequence-dec13.rs").read_bytes()
native=typed.removesuffix("🦀️.rs")+"🧷️native/🦀️.rs"
assert len(str(Path.cwd()/native))<=256 and not Path(native).exists()
anchor=b"pub mod canvas_typed_layers;\n"
assert before_root.count(anchor)==1
addition='\n#[path = "../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧺️typed-layers/🧷️native/🦀️.rs"]\npub mod canvas_paired_native;\n'.encode()
after_root=before_root.replace(anchor,anchor+addition)
after_typed=before_typed+(ticket/"canvas-typed-layer-status-dec13.rs").read_bytes()
helper=(ticket/"canvas-paired-native-producer-dec13.rs").read_bytes()
bases={root:manifest["bases"][root],typed:manifest["bases"][typed],native:None}
stage={"version":1,"id":"wgpu-canvas-paired-native-dec13","lane":"agent","bases":bases,"dependencies":{root:sha256(before_root).hexdigest(),typed:sha256(before_typed).hexdigest()},"parent":{"name":parent.name,"sha256":sha256(parent.read_bytes()).hexdigest()}}
entries={"stage.json":json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),"tree/"+root:after_root,"tree/"+typed:after_typed,"tree/"+native:helper}
out=ticket/"🗑️generated/wgpu-canvas-paired-native-dec13.zip"
with ZipFile(out,"w") as z:
 for name,value in sorted(entries.items()):z.writestr(ZipInfo(name),value,compress_type=ZIP_DEFLATED)
with ZipFile(out) as z:assert z.testzip() is None
print("stage",sha256(out.read_bytes()).hexdigest(),"helper",sha256(helper).hexdigest(),"typed",sha256(after_typed).hexdigest(),"root",sha256(after_root).hexdigest())
