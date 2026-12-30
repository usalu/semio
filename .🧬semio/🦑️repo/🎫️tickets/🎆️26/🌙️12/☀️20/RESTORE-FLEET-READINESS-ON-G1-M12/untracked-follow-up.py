from collections import Counter
import json
from pathlib import Path
import runpy
import stat

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
repo=Path.cwd()
recovery=Path.home()/".local/share/semio/replica-recovery"
status=runpy.run_path(str(ticket/"custody-visible.py"))["enumerate_status"](repo,generated)
wanted={name for state,name,_ in status if state=="??" and "🗑️generated" not in Path(name).parts}
prior={}
for folder in ("source-first","visible","current-42","supplement","live-download-claims","tracked-delta",*("tracked-follow-up-"+suffix for suffix in ("0400","0446","0506","0530","0550","0612","0652","0714","0741","0818"))):
    manifest=recovery/("g1-m12-20261227-"+folder)/"manifest.jsonl"
    with manifest.open() as stream:
        for line in stream:
            row=json.loads(line)
            name=row.get("path")
            if name in wanted and row.get("metadata") and (row.get("kind")=="file" or row.get("stable") is True):
                prior[name]=row["metadata"]
keys=("dev","ino","size","mtime_ns","ctime_ns")
seen=Counter()
changed=[]
for name in sorted(wanted):
    p=repo/name
    try:
        info=p.lstat()
        if not stat.S_ISREG(info.st_mode):
            seen["nonRegular"]+=1
            continue
        if not p.parent.resolve().is_relative_to(repo):
            seen["externalParent"]+=1
            continue
        meta=prior.get(name)
        if meta is not None and all(meta.get(key)==getattr(info,"st_"+key) for key in keys):
            seen["matchedMetadata"]+=1
            continue
        seen["currentChanged"]+=1
        changed.append({"path":name,"size":info.st_size,"hadReceipt":meta is not None})
    except FileNotFoundError:
        seen["absent"]+=1
    except OSError:
        seen["unreadable"]+=1
output=generated/"untracked-0820.json"
totals={"untracked":len(wanted),**seen,"changedBytes":sum(row["size"] for row in changed)}
with output.open("x") as stream:
    json.dump({"summary":totals,"changed":changed},stream,ensure_ascii=False)
print(json.dumps(totals))
