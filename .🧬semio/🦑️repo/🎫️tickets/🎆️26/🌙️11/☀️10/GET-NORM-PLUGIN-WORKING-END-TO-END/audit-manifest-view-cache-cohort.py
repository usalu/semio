from pathlib import Path
from hashlib import sha256
import json

root = Path("/Volumes/semio-store/v1")
origin = root/"origins/g1-server"
head_path=origin/"head.json"
captured=head_path.read_bytes()
head=json.loads(captured)
base = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/"
paths = (base+"🪟️surfaces/🦀️.rs",base+"🏃️runtime/🎞️command/📥️custody/🛂️manifest/metadata.rs")
wanted = ("arm_view_cache","take_view_cache","peek_view_cache")
for n in range(head["segment"]-29,head["segment"]+1):
    p=origin/"segments"/f"{n:012d}.jsonl"
    if not p.is_file() and n<head["segment"]:continue
    with p.open("rb") as f:
        lines=f.read(head["bytes"]).splitlines() if n==head["segment"] else f.read().splitlines()
    for raw in lines:
        r=json.loads(raw)
        name=r.get("path","")
        if not (name in paths or (name.startswith(base) and any(x in name for x in ("view-cache","view_cache")))):
            continue
        d=r.get("sha256")
        if d:
            data=(root/"blobs"/d[:2]/d).read_bytes()
            assert sha256(data).hexdigest()==d
            symbols=[x for x in wanted if x.encode() in data]
        else:symbols=[]
        print(n,r["hlc"],r["operation"],name,r.get("base"),d,symbols)
print("stable",head_path.read_bytes()==captured,"head",head["segment"])
