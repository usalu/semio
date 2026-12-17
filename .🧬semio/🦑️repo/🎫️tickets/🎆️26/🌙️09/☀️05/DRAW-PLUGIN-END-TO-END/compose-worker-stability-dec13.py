"""🧩 Compose disjoint worker reservations, Linux probes and reclaim retry changes."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json

ticket=Path(__file__).parent
out=ticket/"🗑️generated"
name="worker-stability-candidate-dec13"
stages={
    "worker-memory-immediate-tree-dec13":"d4be1d5f9525f7435d68e3000a51183b570b432120b3107b2e437c3b86a5e5f3",
    "worker-linux-bounded-sampling-peer-dec13":"9393e014eb12bf74ac127291e0f1028b47024014b8b442da7435e18359648dc8",
    "worker-peer-disk-failed-reclaim-backoff-dec13":"876449a3a3c5ba544c35f6c0bc625f5382e4932ae0a2785abb6b261ea4cc8644",
}
base={}
tree={}
for child,checksum in stages.items():
    path=out/(child+".zip")
    assert checksum==sha256(path.read_bytes()).hexdigest(),child
    with ZipFile(path) as archive:
        manifest=json.loads(archive.read("stage.json"))
        for path,prior in manifest["bases"].items():
            assert path not in base and len(path.encode("utf-16-le"))//2<=256,path
            source=archive.read("tree/"+path)
            assert sha256(source).hexdigest()==manifest.get("outputs",{}).get(path,sha256(source).hexdigest()),path
            base[path]=prior
            tree[path]=source
manifest={"id":name,"version":1,"bases":base,"outputs":{path:sha256(data).hexdigest() for path,data in tree.items()},"components":stages}
path=out/(name+".zip")
with ZipFile(path,"w") as archive:
    for label,data in sorted({"stage.json":json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode(),
                              **{"tree/"+p:v for p,v in tree.items()}}.items()):
        archive.writestr(ZipInfo(label),data,compress_type=ZIP_DEFLATED)
with ZipFile(path) as archive:
    assert archive.testzip() is None
print(json.dumps({"paths":len(tree),"sha256":sha256(path.read_bytes()).hexdigest()}))
