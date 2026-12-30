"""🔍 Compare the protected staged index with the pinned archived worker branch."""
from collections import Counter
import hashlib,json,os,re,runpy,subprocess,sys
from pathlib import Path

ticket=Path(sys.argv[1])
source=runpy.run_path(str(ticket/"held-queue-working-delta.py"))
head="f7277870b18d964408cebef473913eea67e1f6ed"
tracking="0787ec953e7b2e3d99b740f61f9e43a8c574fe84"
remote="50d29c53c111ca25e3ad8cdd60aba3915e9b435d"
idx=source["VAULT"]/("g1-m12-20261227-index-"+source["INDEX_SHA"][:16])
hold=Path.cwd()/".git/index"
git=["repo","tools","exec","--light","git","--","--no-optional-locks"]
env={k:v for k,v in os.environ.items() if not k.startswith("GIT_")}
env.update(GIT_INDEX_FILE=str(idx),GIT_NO_LAZY_FETCH="1")

def payload(cmd,limit,seconds):
    """🧰 Read a bounded tool result and remove documented wrapper lines."""
    data=subprocess.run(cmd,capture_output=True,env=env,timeout=seconds,check=True).stdout
    if len(data)>limit:
        raise ValueError("tool output exceeded result budget")
    if data.startswith(b"Run "):
        data=data.partition(b"\n")[2]
    footer=data.rfind(b"\nRun ")
    return data[:footer] if footer>=0 else data

def git_delta(args):
    """📚 Decode the NUL-framed raw Git change records."""
    raw=payload(git+["diff","--raw","--no-renames","--no-abbrev","-z"]+args,24*1024**2,25)
    end=raw.rfind(b"\0")
    rows=raw[:end].split(b"\0") if end>=0 else []
    if len(rows)%2:
        raise ValueError("truncated raw delta")
    result={}
    for header,path in zip(rows[::2],rows[1::2]):
        match=re.fullmatch(rb":[0-7]{6} ([0-7]{6}) [a-f0-9]{40} ([a-f0-9]{40}) [AMDT]",header)
        if not match or path in result:
            raise ValueError("unexpected raw delta row")
        result[path]=tuple(x.decode() for x in match.groups())
    return result

source["pinned"](idx,source["INDEX_SHA"])
source["pinned"](hold,source["INDEX_SHA"])
staged=git_delta(["--cached",head,"--"])
earlier=git_delta([head,tracking,"--"])
latest={}
for page in range(1,11):
    endpoint=f"repos/usalu/semio/commits/{remote}?per_page=100&page={page}"
    query="{sha, parents: [.parents[].sha], entries: [.files[] | {filename, previous_filename, status, sha}]}"
    reply=json.loads(payload(["repo","tools","exec","--light","gh","--","api",endpoint,"--jq",query],1024**2,12))
    if reply["sha"]!=remote or reply["parents"]!=[tracking]:
        raise ValueError("hosted preimage or exact commit differs")
    for row in reply["entries"]:
        path=os.fsencode(row["filename"])
        oid=row["sha"]
        status=row["status"]
        if not re.fullmatch("[a-f0-9]{40}",oid) or path in latest:
            raise ValueError("unexpected hosted change row")
        if status=="renamed":
            old=os.fsencode(row["previous_filename"])
            if old in latest:
                raise ValueError("renamed source overlaps another hosted entry")
            latest[old]=("000000","0"*40)
        elif status not in ("added","modified","removed","changed","copied"):
            raise ValueError("unsupported hosted change kind")
        latest[path]=("000000","0"*40) if status=="removed" else (None,oid)
    if len(reply["entries"])<100:
        break
else:
    raise ValueError("hosted file inventory exceeded supported page bound")
source["pinned"](hold,source["INDEX_SHA"])
source["pinned"](idx,source["INDEX_SHA"])
combined={**earlier,**latest}
counts=Counter()
records=[]
for path in sorted(staged.keys() & combined.keys()):
    local,archive=staged[path],combined[path]
    if local[1]!=archive[1]:
        outcome="different"
    elif local[0]==archive[0]:
        outcome="matches_mode_and_oid"
    else:
        outcome="matches_oid_remote_mode_unknown" if archive[0] is None else "different_mode"
    counts[outcome]+=1
    records.append({"path":os.fsdecode(path),"staged":local,"archive":archive,"lastCommitChanged":path in latest,"outcome":outcome})
out=ticket/"🗑️generated/archived-branch-index-overlap-1256.json"
summary={"stagedRows":len(staged),"trackingRows":len(earlier),"latestRows":len(latest),"latestPages":page,"overlap":len(records),"latestOverlap":sum(r["lastCommitChanged"] for r in records),"counts":counts}
with out.open("x") as f:
    json.dump({**summary,"records":records},f,ensure_ascii=False)
print({**summary,"sha256":hashlib.sha256(out.read_bytes()).hexdigest()})
