"""🗃️ Join preserved overlap variants to a pinned historical snapshot projection."""

from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys

TICKET=Path(__file__).parent
OBS=TICKET/"🗑️generated/queue-custody-0937"
ENV={**os.environ,"GIT_OPTIONAL_LOCKS":"0","GIT_NO_LAZY_FETCH":"1","GIT_NO_REPLACE_OBJECTS":"1"}


def staged_sizes(rows):
    """🔢 Resolve sizes of the already verified staged blob objects."""
    wanted=sorted({row["stagedOid"] for row in rows if row["stagedMode"] in ("100644","100755")})
    proc=subprocess.run(["repo","tools","exec","--light","git","--","cat-file","--batch-check=%(objectname) %(objecttype) %(objectsize)"],env=ENV,input=("\n".join(wanted)+"\n").encode(),stdout=subprocess.PIPE,check=True,timeout=20)
    lines=proc.stdout.decode("ascii").splitlines()
    if len(lines)!=len(wanted):raise ValueError("incomplete staged size results")
    results={}
    for expected,line in zip(wanted,lines,strict=True):
        oid,kind,size=line.split()
        if oid!=expected or kind!="blob" or not size.isdecimal():
            raise ValueError("unexpected staged blob identity or size")
        results[oid]=int(size)
    return results


def states(row,snapshot,sizes):
    """🧩 Project exact content semantics while retaining absence separately."""
    work=row["working"]
    if work["stable"] is not True:
        raise ValueError("working overlap observation was unstable")
    if work["kind"]=="absent":
        working=None
    elif work["kind"]=="file":
        working={"operation":"put","sha256":work["sha256"],"bytes":work["bytes"],"executable":bool(work["mode"]&0o100)}
    elif work["kind"]=="link":
        working={"operation":"link","target":work["target"]}
    else: raise ValueError("unsupported observed working path")
    mode=row["stagedMode"]
    if mode=="000000": stage={"operation":"delete"}
    elif mode in ("100644","100755"):
        stage={"operation":"put","sha256":row["stagedSha256"],"bytes":sizes[row["stagedOid"]],"executable":mode=="100755"}
    else: raise ValueError("unsupported staged overlap mode")
    pending=row["operation"]
    if pending[0]=="put":
        _,sha,size,exe=pending
        queued={"operation":"put","sha256":sha,"bytes":size,"executable":exe}
    elif pending[0]=="link": queued={"operation":"link","target":pending[1]}
    elif pending[0]=="delete": queued={"operation":"delete"}
    else: raise ValueError("unsupported queued operation")
    peer=None if snapshot is None else {key:value for key,value in snapshot.items() if key!="hlc"}
    return {"working":working,"staged":stage,"heldQueue":queued,"observedSnapshot":peer}


def main():
    """📋 Preserve all observed roles and count matches without authorizing any apply."""
    archive=Path(sys.argv[1])
    observation=runpy.run_path(str(TICKET/"held-overlap-snapshot-observation.py"))
    names,digest=observation["load_scope"](archive)
    raw=archive.read_bytes()
    if hashlib.sha256(raw).hexdigest()!=digest:raise ValueError("working custody inventory was replaced")
    rows=[json.loads(line) for line in raw.splitlines()]
    history=json.loads((OBS/"historical-snapshot-overlaps.json").read_bytes())
    if history["authoritativeCut"] is not False or history["sha256"]!=observation["EXPECTED_DIGEST"] or history["workingInventorySha256"]!=digest or set(history["rows"])!=names:
        raise ValueError("invalid historical observation linkage")
    sizes=staged_sizes(rows)
    inputs={row["path"]:states(row,history["rows"][row["path"]],sizes) for row in rows}
    classify=runpy.run_path(str(TICKET/"conflict-classifier.py"))["classify_rows"]
    ledger=classify(inputs)
    if set(ledger)!=names:
        raise ValueError("classifier omitted a preserved path")
    agreement=Counter()
    clocks=Counter()
    for row in rows:
        path=row["path"]
        scope=inputs[path]
        actual=history["rows"][path]
        for role in ("working","staged","heldQueue"):
            if scope[role] is None and scope["observedSnapshot"] is None: relation="both-absent"
            else: relation="exact" if scope[role]==scope["observedSnapshot"] else "different"
            agreement[role+"/"+relation]+=1
        if actual is not None:
            relation="equal" if actual["hlc"]==row["hlc"] else "before" if actual["hlc"]<row["hlc"] else "after"
            clocks[relation]+=1
        else:
            clocks["absent"]+=1
    provenance={"workingInventorySha256":digest,"snapshotSha256":history["sha256"],"snapshotName":history["sourceSnapshotName"],"authoritativeCut":False,"paths":len(ledger),"agreementWithHistoricalSnapshot":dict(agreement),"historicalSnapshotClockVersusQueue":dict(clocks)}
    with (OBS/"historical-conflict-ledger.json").open("x") as f: json.dump({"evidence":provenance,"states":inputs,"ledger":ledger},f,separators=(",",":"),ensure_ascii=False)
    print(json.dumps(provenance))


if __name__=="__main__":
    main()
