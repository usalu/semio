import json,re
from pathlib import Path
rows=json.loads(Path(__file__).with_name("🔣️.json").read_text())
for row in rows:
    general=transport=total=0
    for group in row["groups"]:
        for i in range(group["count"]):
            k=group["kind"]; h=format(i,"064x"); name=("unknown-"+str(i)) if k=="unknown" else h+(".json" if k=="json" else ".GZ" if k=="gzip-uppercase" else ".gz")
            total+=1
            if row["scope"]=="snapshots" and k!="gzip-directory" and re.fullmatch(r"[a-f0-9]{64}\.gz",name): transport+=1
            else: general+=1
    accepted=general<=4096 and transport<=16384 and total<=20480
    assert accepted==row["accepted"],row["name"]
    if accepted: assert general==row["kept"]
print("graph inventory oracle passed")
