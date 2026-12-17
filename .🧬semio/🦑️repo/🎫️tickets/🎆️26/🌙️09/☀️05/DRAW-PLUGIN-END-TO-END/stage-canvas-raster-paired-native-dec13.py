"""🖼️ Stage stationary original raster receiving on the guarded mounted parent."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
parent=ticket/"🗑️generated/wgpu-mounted-canvas-stable-preparation-dec13.zip"
assert sha256(parent.read_bytes()).hexdigest()=="897e09b45e9dfec104a5a2913e3b99e14eb06f092f364dd32e9a279c3743065b"
with ZipFile(parent) as z:
 manifest=json.loads(z.read("stage.json"))
 root,=[n[5:] for n in z.namelist() if n.startswith("tree/") and n.endswith("🖱️ui-engine/🦀️.rs")]
 seq,=[n[5:] for n in z.namelist() if n.startswith("tree/") and n.endswith("🧺️raster-sequence/🦀️.rs")]
 before_root=z.read("tree/"+root);before_seq=z.read("tree/"+seq)
assert sha256(before_root).hexdigest()=="8f1a3f14b7f4657b9b7fcd4808c515720b2913a404413846659bd794a09cf55c"
assert sha256(before_seq).hexdigest()=="9dce096365347bc1e89f2f53cf45d923c7e738f70698870fd214edc1988e0992"
assert before_seq==(ticket/"canvas-raster-source-sequence-dec13.rs").read_bytes()
native=seq.removesuffix("🦀️.rs")+"🧷️native/🦀️.rs"
assert len(str(Path.cwd()/native))<=256 and not Path(native).exists()
anchor=b"pub mod canvas_raster_source_sequence;\n";assert before_root.count(anchor)==1
addition='\n#[path = "../../../🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧺️raster-sequence/🧷️native/🦀️.rs"]\npub mod canvas_raster_paired_native;\n'.encode()
after_root=before_root.replace(anchor,anchor+addition)
after_seq=before_seq+(ticket/"canvas-raster-sequence-status-dec13.rs").read_bytes()
helper=(ticket/"canvas-raster-paired-native-dec13.rs").read_bytes()
stage={"version":1,"id":"wgpu-canvas-raster-paired-native-dec13","lane":"agent","bases":{root:manifest["bases"][root],seq:manifest["bases"][seq],native:None},"dependencies":{root:sha256(before_root).hexdigest(),seq:sha256(before_seq).hexdigest()},"parent":{"name":parent.name,"sha256":sha256(parent.read_bytes()).hexdigest()},"requires":["original scene-content witness and mounted producer adoption"]}
entries={"stage.json":json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),"tree/"+root:after_root,"tree/"+seq:after_seq,"tree/"+native:helper}
out=ticket/"🗑️generated/wgpu-canvas-raster-paired-native-dec13.zip"
with ZipFile(out,"w") as z:
 for name,value in sorted(entries.items()):z.writestr(ZipInfo(name),value,compress_type=ZIP_DEFLATED)
with ZipFile(out) as z:assert z.testzip() is None
print("stage",sha256(out.read_bytes()).hexdigest(),"helper",sha256(helper).hexdigest(),"raster",sha256(after_seq).hexdigest(),"root",sha256(after_root).hexdigest())
