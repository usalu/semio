"""🔎 Read the previously pinned historical fleet snapshot for the archived overlap scope."""

import hashlib
import json
import os
from pathlib import Path
import runpy
import signal
import stat
import sys

TICKET=Path(__file__).parent
SNAPSHOT=Path("/Volumes/semio-store/v1/snapshots/g1-server/1798339279667-000000-g1-m22.json")
EXPECTED_BYTES=359098967
EXPECTED_DIGEST="471946ccd5c64f9884d3ac641d4beae26d06a08d94cacde5f014a070a70f5421"
SCANNER=runpy.run_path(str(TICKET/"recovery-snapshot-scan.py"))
SCOPE=SCANNER["scanner"]["scope"]
IDENTITY=SCANNER["identity"]
READER=SCANNER["BoundedSnapshotReader"]


def load_scope(path):
    """🗂️ Read only the bounded and checked local recovery inventory."""
    fd=os.open(path,os.O_RDONLY|os.O_NOFOLLOW)
    with os.fdopen(fd,"rb") as f:
        before=os.fstat(f.fileno())
        if not stat.S_ISREG(before.st_mode) or not 1<=before.st_size<=4*1024*1024:
            raise ValueError("working custody inventory bound")
        raw=f.read(before.st_size+1)
        if len(raw)!=before.st_size or IDENTITY(os.fstat(f.fileno()))!=IDENTITY(before) or IDENTITY(path.lstat())!=IDENTITY(before):
            raise ValueError("working custody inventory changed")
    rows=[json.loads(line,object_pairs_hook=SCANNER["unique_object"]) for line in raw.splitlines()]
    names=[row["path"] for row in rows]
    if len(names)!=906 or len(set(names))!=len(names) or any(type(name) is not str or len(name.encode())>1024 or any(part in ("",".","..",".git") or "\0" in part for part in name.split("/")) for name in names):
        raise ValueError("unexpected historical snapshot scope")
    return set(names),hashlib.sha256(raw).hexdigest()


def observe(path, targets, wanted_bytes, wanted_sha, progress):
    """📌 Decode selected historical rows and reject any unpinned snapshot."""
    named=path.lstat()
    if not stat.S_ISREG(named.st_mode) or named.st_size!=wanted_bytes:
        raise ValueError("unexpected historical snapshot size or type")
    fd=os.open(path,os.O_RDONLY|os.O_NOFOLLOW)
    with os.fdopen(fd,"rb",buffering=0) as stream:
        if IDENTITY(os.fstat(stream.fileno()))!=IDENTITY(named):
            raise ValueError("historical snapshot changed before open")
        result=SCOPE(stream,targets,progress,lambda src,step:READER(src,step,wanted_bytes))
        if IDENTITY(os.fstat(stream.fileno()))!=IDENTITY(named):
            raise ValueError("historical snapshot changed during read")
    if result["sha256"]!=wanted_sha or result["bytes"]!=wanted_bytes or IDENTITY(path.lstat())!=IDENTITY(named):
        raise ValueError("historical snapshot checksum or identity differs")
    if set(result["rows"])!=targets:
        raise ValueError("historical projection omitted a scoped path")
    return result


def expired(*_):
    """⏳ Bound a single read-only snapshot observation."""
    raise TimeoutError("historical overlap snapshot deadline")


def main():
    """📄 Save contextual evidence without publishing recovery authorization."""
    manifest=Path(sys.argv[1])
    targets,scope_digest=load_scope(manifest)
    signal.signal(signal.SIGALRM,expired)
    signal.alarm(48)
    try: result=observe(SNAPSHOT,targets,EXPECTED_BYTES,EXPECTED_DIGEST,lambda total:print(f"Historical snapshot bytes read {total}",file=sys.stderr,flush=True))
    finally:signal.alarm(0)
    result["scope"]="held-overlap-historical-snapshot"
    result["workingInventorySha256"]=scope_digest
    result["sourceSnapshotName"]=SNAPSHOT.name
    result["authoritativeCut"]=False
    output=TICKET/"🗑️generated/queue-custody-0937/historical-snapshot-overlaps.json"
    with output.open("x") as f: json.dump(result,f,ensure_ascii=False,separators=(",",":"))
    print(json.dumps({"bytes":result["bytes"],"sha256":result["sha256"],"scopedPaths":len(targets),"presentRows":sum(row is not None for row in result["rows"].values()),"cursorNames":len(result["metadata"]["cursors"]),"workingInventorySha256":scope_digest}))


if __name__=="__main__":
    main()
