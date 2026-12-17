"""🩺 Stage one immediate real-tree sample on the guarded cancelled-tree pool."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
parent=generated/"worker-memory-cancelled-tree-dec13.zip"
assert sha256(parent.read_bytes()).hexdigest()=="f81c7b2589573b731a890c3d470ccc980424158a4712d7c496cdda7a295f2fe4"
with ZipFile(parent) as z:
 stage=json.loads(z.read("stage.json"))
 path,=stage["bases"]
 before=z.read("tree/"+path)
modules=json.loads((generated/"worker-memory-peer-modules-dec13.json").read_text())
assert modules["candidate"]["path"]==path and modules["candidate"]["body"].encode()==before
assert sha256(before).hexdigest()==modules["candidate"]["sha"]
anchor=b'   });\n });\n const execute=async(request,{signal,onProgress,wantsReport,rank,spawned}={})=>{'
assert before.count(anchor)==1
after=before.replace(anchor,b'   });\n   if(worker.pid!==undefined&&observe!==undefined&&!treeSamplePending)sampleTree(worker.pid);\n });\n const execute=async(request,{signal,onProgress,wantsReport,rank,spawned}={})=>{')
name="worker-memory-immediate-tree-dec13"
manifest={"id":name,"title":"Sample Each Worker Tree Immediately","bases":{path:stage["bases"][path]},"dependencies":{path:sha256(before).hexdigest()},"parent":{"name":parent.name,"sha256":sha256(parent.read_bytes()).hexdigest()}}
out=generated/(name+".zip")
with ZipFile(out,"w") as z:
 for name,data in sorted({"stage.json":json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode(),"tree/"+path:after}.items()):z.writestr(ZipInfo(name),data,compress_type=ZIP_DEFLATED)
modules["candidate"]["body"]=after.decode();modules["candidate"]["sha"]=sha256(after).hexdigest()
(generated/"worker-memory-immediate-peer-modules-dec13.json").write_text(json.dumps(modules,ensure_ascii=False))
print("archive",sha256(out.read_bytes()).hexdigest(),"source",sha256(after).hexdigest(),"ancestor",sha256(before).hexdigest())
