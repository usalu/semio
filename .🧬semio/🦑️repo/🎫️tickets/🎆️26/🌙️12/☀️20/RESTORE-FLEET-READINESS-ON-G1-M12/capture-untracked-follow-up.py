from collections import Counter
import json
import os
from pathlib import Path
import runpy
import sys

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
observation=json.loads((generated/"untracked-0820.json").read_bytes())
rows=observation["changed"]
assert len(rows)==len({row["path"] for row in rows})==870
assert sum(row["size"] for row in rows)==3870452
for row in rows:
    path=Path(row["path"])
    assert not path.is_absolute() and ".." not in path.parts and "🗑️generated" not in path.parts
root=Path.cwd()
recovery=Path.home()/".local/share/semio/replica-recovery/g1-m12-20261227-untracked-0820"
os.umask(0o077)
recovery.mkdir()
capturer=runpy.run_path(str(ticket/"custody-current.py"))["main"]
selection_root=generated/"ut0820"
selection_root.mkdir()
stats=Counter()
for start in range(0,len(rows),100):
    shard=f"{start//100:02d}"
    selected=selection_root/shard
    selected.mkdir()
    with (selected/"verification.jsonl").open("x") as stream:
        for row in rows[start:start+100]:
            stream.write(json.dumps({"path":row["path"],"ok":False},ensure_ascii=False)+"\n")
    output=recovery/shard
    error=capturer(root,selected,output,"current Git-visible untracked file scope; not an atomic snapshot")
    receipt=json.loads((output/("incomplete.json" if error else "captured.json")).read_bytes())
    for key in ("attempted","files","errors","source_bytes"):
        stats[key]+=receipt[key]
print(json.dumps({"recovery":str(recovery),**stats}))
raise SystemExit(bool(stats["errors"]))
