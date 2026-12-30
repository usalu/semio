"""🔎 Bind absent working paths to preserved staged entries and private pack indexes."""
from collections import Counter
import hashlib,json,mmap,os,runpy,sys
from pathlib import Path

ticket=Path(sys.argv[1])
source=runpy.run_path(str(ticket/"held-queue-working-delta.py"))
packs=runpy.run_path(str(ticket/"private-checkpoint-pack-plan.py"))
reader=runpy.run_path(str(ticket/"verify-git-index-custody.py"))
scratch=ticket/"🗑️generated"
observed=source["pinned"](scratch/"visible-absent-audit-1240.json","8386b5211e2b687365d50a4982f00446bc032e53752339ed9207dd5be28f713c")
rows=json.loads(observed)["records"]
wanted={os.fsencode(r["path"]) for r in rows if r["deletion"]=="working"}
if len(wanted)!=2042:
    raise ValueError("unexpected worktree absence scope")
index=source["VAULT"]/("g1-m12-20261227-index-"+source["INDEX_SHA"][:16])
source["pinned"](index,source["INDEX_SHA"])
records={}
for (path,stage),mode,oid,*_ in reader["index"](index):
    if path in wanted:
        if stage!=0 or mode not in (0o100644,0o100755,0o120000) or path in records:
            raise ValueError("unexpected staged entry at an absent working path")
        records[path]=(mode,oid)
if len(records)!=len(wanted):
    raise ValueError("missing staged entries in the private index")
remaining={oid for _,oid in records.values()}
locations={}
counts=Counter()
for name,expected,field in (
    ("g1-m12-20261227-private-checkpoint-packs-1212","84bc4558009407b46c8d421d69834cdfbd45badfb8132ceb223b73cdccc9f5c0","files"),
    ("g1-m12-20261227-local-git-pack-supplement-1225","ec1d9fb19cd3daab5308905ec16f82a0049d898400b4c5f8f9b903f1f47288f0","clones"),
):
    directory=source["VAULT"]/name
    m=json.loads(source["pinned"](directory/"manifest.json",expected))
    for row in m[field]:
        if not row["name"].endswith(".idx"):
            continue
        path=directory/"objects/pack"/row["name"]
        if packs["identity"](path.lstat())!=row["cloneIdentity"]:
            raise ValueError("pack index identity changed")
        with packs["regular"](path) as file,mmap.mmap(file.fileno(),0,access=mmap.ACCESS_READ) as data:
            matches=packs["match"](data,remaining)
        if packs["identity"](path.lstat())!=row["cloneIdentity"]:
            raise ValueError("pack index identity changed while checking")
        for oid in matches:
            locations[oid]=row["name"]
        remaining.difference_update(matches)
        counts[row["name"]]+=len(matches)
source["pinned"](Path.cwd()/".git/index",source["INDEX_SHA"])
out=scratch/"visible-absent-index-1242.json"
result={"paths":len(records),"uniqueObjects":len(locations)+len(remaining),"missingObjects":len(remaining),"packIndexHits":counts}
with out.open("x") as f:
    json.dump({**result,"pathsWithStagedEvidence":[{"path":os.fsdecode(p),"mode":oct(m),"oid":oid.hex(),"privatePackIndex":locations.get(oid)} for p,(m,oid) in records.items()]},f,ensure_ascii=False)
print({**result,"sha256":hashlib.sha256(out.read_bytes()).hexdigest()})
