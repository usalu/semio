"""🔐 Verify additional peer-observed blob bytes outside the held queue audit."""
import argparse
from collections import Counter
import json
from pathlib import Path
import runpy
import signal

ticket=Path(__file__).parent
review=runpy.run_path(str(ticket/"held-new-put-later-events.py"))
reader=runpy.run_path(str(ticket/"held-blob-presence.py"))
destination=review["DEST"]/"new-put-peer-hash"
verify=reader["verify_blob"]


def requirements():
    """📌 Calculate peer-only digest requests from the exact observed inputs."""
    pinned=review["pinned"]
    base=review["DEST"]
    old=json.loads(pinned(base/"new-put-historical-snapshot-1055.json","6288d6b5de6637ad36eda438ec89e9370055d96465d768e6a82360669912e3ab"))["rows"]
    recent=json.loads(pinned(base/"new-put-later-events-1053.json","9791101d7f1226667f5dad03352d68cf55c908b177b48f771a13e26dfdf45164"))["events"]
    held=review["VAULT"]/"held-queue-8997-verified-content.json"
    known=dict(json.loads(pinned(held,"dd8238a04cad0bb5abe91400e3fd2dbb80f9ebbb1a7f3d51b7424a66edc65d55"))["entries"])
    candidates={}
    events=[row["event"] for group in recent.values() for row in group]
    for row in list(old.values())+events:
        if row is not None and row["operation"]=="put":
            digest,size=row["sha256"],row["bytes"]
            if candidates.setdefault(digest,size)!=size or digest in known and known[digest]!=size:
                raise ValueError("conflicting payload length")
    remaining=sorted((digest,size) for digest,size in candidates.items() if digest not in known)
    if len(candidates)!=1524 or len(remaining)!=495 or sum(size for _,size in remaining)!=23840682:
        raise ValueError("unexpected peer payload scope")
    return remaining


def check_summary(scope):
    """🧮 Check every completed group against the independently selected digest scope."""
    counts=Counter()
    verified_bytes=0
    missed=[]
    for group,(start,batch) in enumerate(reader["content_groups"](scope)):
        target=destination/f"{group:03d}.json"
        try:
            rows=json.loads(target.read_bytes())
        except FileNotFoundError:
            missed.append(group)
            continue
        counts.update(reader["checked_rows"](rows,batch,{"verified","digest-mismatch","size-mismatch","missing","unstable","unreadable","unsafe"}))
        verified_bytes+=sum(row["bytes"] for row in rows if row["status"]=="verified")
    print(json.dumps({"scope":len(scope),"counts":counts,"verifiedBytes":verified_bytes,"missingGroups":missed}))


def main():
    """🔬 Observe full contents in small resumable groups and publish only local evidence."""
    options=argparse.ArgumentParser(description=__doc__)
    options.add_argument("start",type=int,nargs="?")
    options.add_argument("end",type=int,nargs="?")
    args=options.parse_args()
    scope=requirements()
    if args.start is None:
        check_summary(scope)
        return
    groups=list(reader["content_groups"](scope))
    if args.end is None or not 0<=args.start<args.end<=len(groups):
        options.error("invalid group range")
    destination.mkdir(exist_ok=True)
    signal.signal(signal.SIGALRM,reader["expire"])
    signal.alarm(90)
    try:
        for index in range(args.start,args.end):
            target=destination/f"{index:03d}.json"
            if target.is_file():
                continue
            _,batch=groups[index]
            rows=reader["inspect_batch"](reader["STORE"],batch,verify)
            reader["save"](target,rows)
            print(json.dumps({"group":index,"statuses":Counter(row["status"] for row in rows)}),flush=True)
    finally:
        signal.alarm(0)


if __name__=="__main__":
    main()
