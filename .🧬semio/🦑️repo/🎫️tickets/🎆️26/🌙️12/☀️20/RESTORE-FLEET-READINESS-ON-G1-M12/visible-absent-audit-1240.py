"""🗃️ Verify tracked deletion scope before any future reconciliation."""
from collections import Counter,defaultdict
import hashlib,json,os,runpy,stat,sys
from pathlib import Path

ticket=Path(sys.argv[1])
root=Path.cwd()
helper=runpy.run_path(str(ticket/"held-working-variant-custody-1231.py"))
source=helper["SOURCE"]
vault=source["VAULT"]
scratch=ticket/"🗑️generated"
source["pinned"](root/".git/index",source["INDEX_SHA"])
rows=runpy.run_path(str(ticket/"custody-visible.py"))["enumerate_status"](root,scratch)
archived=defaultdict(set)
prefix="g1-m12-20261227-"
for manifest in sorted(vault.glob(prefix+"*/manifest.jsonl"))+sorted((vault/(prefix+"untracked-0820")).glob("*/manifest.jsonl")):
    with manifest.open() as f:
        for line in f:
            row=json.loads(line)
            if row.get("error") or not row.get("stable",True) or not row.get("id") or not row.get("path"):
                continue
            if row.get("clone_sha256") or row.get("kind")=="file":
                data=row.get("metadata") or {}
                file=manifest.parent/"b"/row["id"]
                if file.is_file() and data.get("size")==file.stat().st_size:
                    archived[row["path"]].add(str(manifest.parent.relative_to(vault)))
states=defaultdict(set)
for state,name,old in rows:
    states[name].add(state)
counts=Counter()
records=[]
for name,values in sorted(states.items()):
    try:
        (root/name).lstat()
    except FileNotFoundError:
        pass
    else:
        continue
    in_stage=any(v[0]=="D" for v in values)
    in_work=any(v[1]=="D" and v!="??" for v in values)
    kind="both" if in_stage and in_work else "staged" if in_stage else "working" if in_work else "other"
    copies=sorted(archived[name])
    counts[(kind,bool(copies))]+=1
    records.append({"path":name,"states":sorted(values),"deletion":kind,"earlier_file_copies":copies})
source["pinned"](root/".git/index",source["INDEX_SHA"])
report={"statusRows":len(rows),"uniqueNames":len(states),"absentRows":len(records),"counts":{f"{kind}:{evidence}":n for (kind,evidence),n in sorted(counts.items())},"records":records}
out=scratch/"visible-absent-audit-1240.json"
with out.open("x") as f:
    json.dump(report,f,ensure_ascii=False)
print({**{k:v for k,v in report.items() if k!="records"},"sha256":hashlib.sha256(out.read_bytes()).hexdigest()})
