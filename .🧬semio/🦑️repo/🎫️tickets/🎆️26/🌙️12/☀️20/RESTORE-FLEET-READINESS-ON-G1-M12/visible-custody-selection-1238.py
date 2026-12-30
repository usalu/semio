from collections import Counter, defaultdict
import hashlib, json, os, runpy, stat, sys
from pathlib import Path

ticket=Path(sys.argv[1])
root=Path.cwd()
helper=runpy.run_path(str(ticket/"held-working-variant-custody-1231.py"))
source=helper["SOURCE"]
vault=source["VAULT"]
scratch=ticket/"🗑️generated"
source["pinned"](root/".git/index", source["INDEX_SHA"])
keys=("dev","ino","mode","size","mtime_ns","ctime_ns")
prior=defaultdict(set)
prefix="g1-m12-20261227-"
names=["visible","current-42","supplement","live-download-claims","tracked-delta",*[p.name.removeprefix(prefix) for p in sorted(vault.glob(prefix+"tracked-follow-up-*"))],*[str(p.relative_to(vault)).removeprefix(prefix) for p in sorted((vault/(prefix+"untracked-0820")).iterdir()) if p.is_dir()]]
for name in names:
    archive=vault/(prefix+name)
    with (archive/"manifest.jsonl").open() as manifest:
        for line in manifest:
            row=json.loads(line)
            m=row.get("metadata",{})
            if (row.get("kind")=="file" or row.get("clone_sha256")) and not row.get("error") and row.get("stable",True) and all(k in m for k in keys):
                for folder in ("b","files"):
                    clone=archive/folder/row["id"]
                    if clone.is_file() and clone.stat().st_size==m["size"]:
                        prior[row["path"]].add(tuple(m[k] for k in keys))
                        break
status=runpy.run_path(str(ticket/"custody-visible.py"))["enumerate_status"](root,scratch)
counts=Counter()
selected=[]
for name in sorted({name for state,name,old in status}):
    p=root/name
    if any(part in (".git",".cache","🗑️generated") for part in Path(name).parts):
        counts["excluded"]+=1
        continue
    try:
        m=p.lstat()
    except FileNotFoundError:
        counts["absent"]+=1
        continue
    if not stat.S_ISREG(m.st_mode):
        counts["other_kind"]+=1
        continue
    if tuple(getattr(m,"st_"+k) for k in keys) in prior[name]:
        counts["metadata_match"]+=1
        continue
    selected.append({"path":name,"bytes":m.st_size})
    counts["candidates"]+=1
source["pinned"](root/".git/index", source["INDEX_SHA"])
result={"status_rows":len(status),"counts":counts,"candidate_bytes":sum(row["bytes"] for row in selected),"largest":sorted((row["bytes"] for row in selected),reverse=True)[:12],"selection":selected}
with (scratch/"visible-custody-selection-1238.json").open("x") as out:
    json.dump(result,out,ensure_ascii=False)
print({k:v for k,v in result.items() if k!="selection"})
