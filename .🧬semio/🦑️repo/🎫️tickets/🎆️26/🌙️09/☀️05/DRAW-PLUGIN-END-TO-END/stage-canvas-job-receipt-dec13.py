"""🧾 Assemble a guarded Source receipt transaction against the current Draw candidate."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import sys

ticket=Path(__file__).parent
out=ticket/"🗑️generated"
name="wgpu-canvas-job-receipt-dec13"
parent=out/"wgpu-mounted-canvas-managed-loan-candidate-dec13.zip"
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=="8f2ca02bc89f823d3cd784f903bbc0794c11ebdb7fd27c79cd3a5c731a45c7d6"
prefix="🧰️framework/🔨️modules/🧵️job/"
context=prefix+"⏱️context/🦀️.rs"
receipt=prefix+"⏱️context/🧾️retained-receipt/🦀️.rs"
budget=prefix+"📬️outcome/🪙️budget/🦀️.rs"
with ZipFile(parent) as archive:
    assert all("tree/"+path not in archive.namelist() for path in (context,receipt,budget))
inputs={path:Path(path).read_bytes() for path in (context,budget)}
if "--peer" in sys.argv:
    with ZipFile(out/(name+"-peer.zip")) as archive:
        capture=json.loads(archive.read("manifest.json"))
        heads=dict(capture["entries"])
        heads.update((row["path"],row) for row in sorted(capture["matches"],key=lambda row:row["hlc"]))
        inputs={path:archive.read("peer/"+heads[path]["sha256"]) for path in (context,budget)}
        assert all(sha256(data).hexdigest()==heads[path]["sha256"] for path,data in inputs.items())
    name+="r2"
facade=prefix+"⏱️context/🪟️facade/🦀️.rs"
if "--export" in sys.argv:
    assert name.endswith("r2")
    with ZipFile(out/(name+"-dependencies-peer.zip")) as archive:
        capture=json.loads(archive.read("manifest.json"))
        heads=dict(capture["entries"])
        heads.update((row["path"],row) for row in sorted(capture["matches"],key=lambda row:row["hlc"]))
        inputs[facade]=archive.read("peer/"+heads[facade]["sha256"])
        assert sha256(inputs[facade]).hexdigest()==heads[facade]["sha256"]
    name=name.removesuffix("r2")+"r3"
outputs={path:data.decode() for path,data in inputs.items()}
if facade in outputs:
    anchor="OriginalReceivingPrimary, OriginalRetainedLoanIdentity,"
    assert outputs[facade].count(anchor)==1
    outputs[facade]=outputs[facade].replace(anchor,anchor+" OriginalRetainedReceipt,")

outputs[receipt]=(ticket/"original-retained-receipt-dec13.rs").read_text()
assert not Path(receipt).exists()
anchor="#[path=\"../📬️outcome/⏸️continuation/🦀️.rs\"]"
assert outputs[context].count(anchor)==1
outputs[context]=outputs[context].replace(anchor,'''#[path="🧾️retained-receipt/🦀️.rs"]
mod retained_receipt;
pub use retained_receipt::OriginalRetainedReceipt;
'''+anchor)
anchor=" pub fn record_retained(&mut self,progress:P)->Result<(),ValueError>{"
assert outputs[budget].count(anchor)==1
outputs[budget]=outputs[budget].replace(anchor,(ticket/"original-return-conserved-receipt-dec13.rs").read_text()+anchor)
manifest={"id":name,"version":1,"parent":{"name":parent.name,"sha256":parent_sha},
 "bases":{**{p:sha256(data).hexdigest() for p,data in inputs.items()},receipt:None},"dependencies":{},
 "requires":["producer records the one physical receipt while the original loan is live","the renderer settles outstanding frame receipts before further shared Source spend"]}
path=out/(name+".zip")
with ZipFile(path,"w") as archive:
    for label,data in sorted({"stage.json":json.dumps(manifest,ensure_ascii=False,sort_keys=True),
                             **{"tree/"+p:v for p,v in outputs.items()}}.items()):
        archive.writestr(ZipInfo(label),data.encode(),compress_type=ZIP_DEFLATED)
print(json.dumps({"paths":len(outputs),"sha256":sha256(path.read_bytes()).hexdigest()}))
