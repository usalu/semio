"""📦 Capture and verify the bounded Git-visible working delta in private custody."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import runpy
import shutil

TICKET=Path(__file__).resolve().parent
BASE=runpy.run_path(str(TICKET/"held-working-variant-custody-1231.py"))
SOURCE=BASE["SOURCE"]
ROOT=BASE["REPO"]
VAULT=SOURCE["VAULT"]
FLAGS=BASE["FLAGS"]
DEST=VAULT/"g1-m12-20261227-visible-delta-1238"
INPUT=TICKET/"🗑️generated/visible-custody-selection-1238.json"


def main():
    """🔒 Keep individually verified current contents and every unresolved path."""
    raw=INPUT.read_bytes()
    rows=json.loads(raw)["selection"]
    if len(rows)!=896 or len({row["path"] for row in rows})!=896 or sum(row["bytes"] for row in rows)!=9168642:
        raise ValueError("unexpected capture scope")
    for row in rows:
        path=Path(row["path"])
        if path.is_absolute() or any(part in (".git",".cache","..","🗑️generated") for part in path.parts):
            raise ValueError("invalid scope")
    index=ROOT/".git/index"
    SOURCE["pinned"](index,SOURCE["INDEX_SHA"])
    if VAULT.is_symlink() or VAULT.stat().st_dev!=ROOT.stat().st_dev or shutil.disk_usage(VAULT).free<5*1024**3:
        raise ValueError("unexpected recovery volume or inadequate free space")
    os.umask(0o077)
    DEST.mkdir(mode=0o700)
    files=DEST/"files"
    files.mkdir(mode=0o700)
    root_fd=os.open(ROOT,FLAGS)
    files_fd=os.open(files,FLAGS)
    counts=Counter()
    total=0
    ledger=DEST/"working.jsonl"
    try:
        with ledger.open("x",encoding="utf-8") as events:
            for i,row in enumerate(rows):
                artifact=f"{i:04d}"
                events.write(json.dumps({"phase":"intent",**row,"artifact":artifact},ensure_ascii=False)+"\n")
            events.flush()
            os.fsync(events.fileno())
            for i,row in enumerate(rows):
                artifact=f"{i:04d}"
                try:
                    saved=BASE["HELPER"]["capture"](root_fd,files_fd,row["path"],artifact,min(4194304,32*1024**2-total))
                except (OSError,ValueError) as error:
                    saved={"kind":"error","stable":False,"error":type(error).__name__}
                outcome=saved["kind"] if saved["stable"] else "deferred"
                counts[outcome]+=1
                if outcome=="file":
                    total+=saved["bytes"]
                events.write(json.dumps({"phase":"result","path":row["path"],"artifact":artifact,"outcome":outcome,"working":saved},ensure_ascii=False)+"\n")
                if i%64==0:
                    events.flush()
                    os.fsync(events.fileno())
            events.flush()
            os.fsync(events.fileno())
        os.fsync(files_fd)
    finally:
        os.close(files_fd)
        os.close(root_fd)
    SOURCE["pinned"](index,SOURCE["INDEX_SHA"])
    result={"version":1,"selectionSha256":hashlib.sha256(raw).hexdigest(),"rows":len(rows),"outcomes":counts,
            "verifiedBytes":total,"ledgerSha256":hashlib.sha256(ledger.read_bytes()).hexdigest()}
    with (DEST/"manifest.json").open("x",encoding="utf-8") as file:
        BASE["record"](file,result)
    for folder in (DEST,VAULT):
        fd=os.open(folder,FLAGS)
        try:
            os.fsync(fd)
        finally:
            os.close(fd)
    print(json.dumps({**result,"receiptSha256":hashlib.sha256((DEST/"manifest.json").read_bytes()).hexdigest()}))


if __name__=="__main__":
    main()
