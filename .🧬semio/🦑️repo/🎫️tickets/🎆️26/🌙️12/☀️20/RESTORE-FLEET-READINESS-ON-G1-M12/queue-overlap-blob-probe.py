"""🔎 Verify historical queued bytes for every staged-overlap put, in resumable batches."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import runpy
import signal
import sys

TICKET=Path(__file__).parent
OBS=TICKET/"🗑️generated/queue-custody-0937"
OUTPUT=OBS/"overlap-blob-batches"
STORE=Path("/Volumes/semio-store/v1/blobs")
BATCH=40


def checkpoint_requests():
    """📌 Pin the exact unique digest and byte requirements from the overlap inventory."""
    required={}
    with (OBS/"staged-overlaps.jsonl").open() as stream:
        for row in map(json.loads,stream):
            event=row["operation"]
            if event[0]!="put": continue
            digest,size=event[1:3]
            if required.setdefault(digest,size)!=size:
                raise ValueError("inconsistent queued size")
    if len(required)!=900 or sum(required.values())!=155178680 or max(required.values())>8*1024*1024:
        raise ValueError("unexpected historical blob scope")
    return sorted(required.items())


def batch_status(records,requirements):
    """🧾 Check a stored batch against the exact pinned request slice."""
    if [(row["sha256"],row["bytes"]) for row in records]!=requirements:
        raise ValueError("stored batch does not match the pinned scope")
    counts=Counter(row["status"] for row in records)
    if any(status not in {"verified","missing","mismatch","unreadable"} for status in counts):
        raise ValueError("invalid batch outcome")
    return counts


def main():
    """📄 Save small receipts without copying or changing network files."""
    read=runpy.run_path(str(TICKET/"queue-private-ref-custody.py"))["ref_bytes"]
    start,limit=map(int,sys.argv[1:])
    if not 0<=start<23 or not 1<=limit<=23:raise ValueError("batch range")
    requests=checkpoint_requests()
    OUTPUT.mkdir(exist_ok=True)
    total=Counter()
    for batch in range(start,min(23,start+limit)):
        entries=requests[batch*BATCH:(batch+1)*BATCH]
        target=OUTPUT/f"{batch:02d}.json"
        if target.is_file():
            records=json.loads(target.read_bytes())
        else:
            records=[]
            for digest,size in entries:
                try:
                    raw=read(STORE,digest[:2]+"/"+digest,size)
                    status="missing" if raw is None else "verified" if len(raw)==size and hashlib.sha256(raw).hexdigest()==digest else "mismatch"
                except (OSError,ValueError):
                    status="unreadable"
                records.append({"sha256":digest,"bytes":size,"status":status})
            with target.open("x") as stream: json.dump(records,stream,separators=(",",":"))
        total.update(batch_status(records,entries))
        print(json.dumps({"batch":batch,"observed":dict(total)}),flush=True)


def expired(*_):
    """⏳ Bound one observation while preserving finished batch receipts."""
    raise TimeoutError("overlap blob deadline")


if __name__=="__main__":
    signal.signal(signal.SIGALRM,expired)
    signal.alarm(48)
    try: main()
    finally: signal.alarm(0)
