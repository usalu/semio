"""🔍 Identify existing local files ignored by Git within the saved receive queue."""
from collections import Counter
import hashlib,json,os,runpy,stat,subprocess
from pathlib import Path

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
source=runpy.run_path(str(ticket/"held-queue-working-delta.py"))
pinned=source["pinned"]
root=Path.cwd()
pinned(root/".git/index",source["INDEX_SHA"])
records={}
for line in pinned(source["OBS"]/"rows.jsonl",source["QUEUE_SHA"]).splitlines():
    row=json.loads(line)
    name=row["path"]
    path=Path(name)
    if path.is_absolute() or ".." in path.parts or name in records:
        raise ValueError("unexpected held path")
    records[name]=row
if len(records)!=42324:
    raise ValueError("held scope moved")
counts=Counter()
visible={}
for name,row in records.items():
    path=Path(name)
    if any(part in (".git",".cache",".claude","🗑️generated") for part in path.parts):
        counts["privateNamespace"]+=1
        continue
    try:
        info=(root/path).lstat()
    except FileNotFoundError:
        counts["absent"]+=1
        continue
    if not stat.S_ISREG(info.st_mode):
        counts["otherKind"]+=1
        continue
    visible[name]=info.st_size
idx=source["VAULT"]/("g1-m12-20261227-index-"+source["INDEX_SHA"][:16])
pinned(idx,source["INDEX_SHA"])
reader=runpy.run_path(str(ticket/"verify-git-index-custody.py"))
eligible={os.fsencode(name) for name in visible}
for (path,_),*unused in reader["index"](idx):
    eligible.discard(path)
counts["trackedPresent"]=len(visible)-len(eligible)
request=b"".join(name+b"\0" for name in sorted(eligible))
if len(request)>10*1024**2:
    raise ValueError("Git ignore query exceeded input bound")
git=["repo","tools","exec","--light","git","--","--no-optional-locks","check-ignore","--no-index","--stdin","-z"]
reply=subprocess.run(git,input=request,capture_output=True,timeout=30)
if reply.returncode not in (0,1) or len(reply.stdout)>10*1024**2:
    raise ValueError("Git ignore query failed or exceeded its output bound")
tokens=reply.stdout.split(b"\0")
if tokens[-1]:
    raise ValueError("incomplete Git ignore response")
ignored=[os.fsdecode(name) for name in tokens[:-1]]
if len(ignored)!=len(set(ignored)) or any(os.fsencode(name) not in eligible for name in ignored):
    raise ValueError("unexpected Git ignore results")
pinned(root/".git/index",source["INDEX_SHA"])
ignored=set(ignored)
ignored=[name for name in sorted(map(os.fsdecode,eligible)) if name not in ignored]
out=generated/"held-untracked-paths-1344.json"
summary={"presentRegular":len(visible),"eligibleUntracked":len(eligible),"untrackedRegular":len(ignored),"untrackedBytes":sum(visible[name] for name in ignored),"counts":counts}
with out.open("x") as f:
    json.dump({**summary,"records":[{"path":name,"bytes":visible[name],"queue":records[name]["operation"]} for name in ignored]},f,ensure_ascii=False)
print({**summary,"sha256":hashlib.sha256(out.read_bytes()).hexdigest()})
