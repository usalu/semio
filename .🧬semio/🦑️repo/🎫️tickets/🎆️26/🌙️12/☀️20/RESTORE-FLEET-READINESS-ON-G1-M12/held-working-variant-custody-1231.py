"""📦 Preserve current working variants that differ from held-queue custody receipts."""

from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import runpy

TICKET=Path(__file__).resolve().parent
REPO=TICKET.parents[6]
HELPER=runpy.run_path(str(TICKET/"queue-overlap-working-custody.py"))
SOURCE=runpy.run_path(str(TICKET/"held-queue-working-delta.py"))
DEST=SOURCE["VAULT"]/"g1-m12-20261227-working-variants-1231"
INPUT=TICKET/"🗑️generated/held-working-receipts-refresh-1230.json"
INPUT_SHA="ebba01b1f1ff0314e622e98bd447e4105cc66d6c099acd8b16b5f07de89198b1"
FLAGS=os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW


def inputs():
    """📌 Check exact observed inputs before creating a private archive."""
    raw=SOURCE["pinned"](INPUT,INPUT_SHA)
    rows=json.loads(raw)["variants"]
    if len(rows)!=72 or len({row["path"] for row in rows})!=72:
        raise ValueError("working receipt scope moved")
    count=0
    for row in rows:
        value=row["working"]
        if (value["operation"]!="put" or type(value["bytes"]) is not int or not 0<=value["bytes"]<=64*1024**2
                or type(value["executable"]) is not bool or not re.fullmatch("[a-f0-9]{64}",value["sha256"])):
            raise ValueError("invalid pinned working content")
        count+=value["bytes"]
    if count!=20271551:
        raise ValueError("working receipt byte scope moved")
    return rows


def match(row,saved):
    """🔏 Require content, length and executable state from the bounded preimage."""
    expected=row["working"]
    return (saved.get("kind")=="file" and saved["stable"] and saved["sha256"]==expected["sha256"]
            and saved["bytes"]==expected["bytes"] and bool(saved["mode"]&0o100)==expected["executable"])


def record(file,row):
    """📓 Write one durable create-only custody ledger event."""
    file.write(json.dumps(row,ensure_ascii=False,separators=(",",":"))+"\n")
    file.flush()
    os.fsync(file.fileno())


def main():
    """🔒 Keep each inspected original and all custody results under private permissions."""
    rows=inputs()
    index=REPO/".git/index"
    SOURCE["pinned"](index,SOURCE["INDEX_SHA"])
    stage=SOURCE["VAULT"]
    if stage.is_symlink() or stage.stat().st_dev!=REPO.stat().st_dev:
        raise ValueError("custody requires the same physical volume")
    old_umask=os.umask(0o077)
    try:
        DEST.mkdir(mode=0o700)
        files=DEST/"files"
        files.mkdir(mode=0o700)
        root_fd=os.open(REPO,FLAGS)
        files_fd=os.open(files,FLAGS)
        outcomes=Counter()
        total=0
        try:
            with (DEST/"working.jsonl").open("x",encoding="utf-8") as ledger:
                for i,row in enumerate(rows):
                    name=f"{i:04d}-{row['working']['sha256'][:20]}"
                    record(ledger,{"phase":"intent","path":row["path"],"artifact":name,"expected":row["working"]})
                    try:
                        saved=HELPER["capture"](root_fd,files_fd,row["path"],name,row["working"]["bytes"])
                    except (OSError,ValueError) as error:
                        saved={"kind":"error","stable":False,"error":type(error).__name__}
                    state="verified" if match(row,saved) else "deferred"
                    outcomes[state]+=1
                    if state=="verified":
                        total+=saved["bytes"]
                    record(ledger,{"phase":"result","path":row["path"],"artifact":name,"status":state,"working":saved})
            os.fsync(files_fd)
        finally:
            os.close(files_fd)
            os.close(root_fd)
        SOURCE["pinned"](index,SOURCE["INDEX_SHA"])
        data={"version":1,"observedVariantsSha256":INPUT_SHA,"rows":len(rows),"outcomes":outcomes,"verifiedBytes":total,
              "ledgerSha256":hashlib.sha256((DEST/"working.jsonl").read_bytes()).hexdigest()}
        with (DEST/"manifest.json").open("x",encoding="utf-8") as file:
            record(file,data)
        for directory in (DEST,stage):
            fd=os.open(directory,FLAGS)
            try:
                os.fsync(fd)
            finally:
                os.close(fd)
    finally:
        os.umask(old_umask)
    print(json.dumps({**data,"receiptSha256":hashlib.sha256((DEST/"manifest.json").read_bytes()).hexdigest()}))


if __name__=="__main__":
    main()
