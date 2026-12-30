"""🔒 Preserve nonignored untracked variants absent from verified private custody."""
from collections import Counter,defaultdict
import hashlib,json,os,runpy,stat
from pathlib import Path

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
source=runpy.run_path(str(ticket/"held-queue-working-delta.py"))
ops=runpy.run_path(str(ticket/"queue-overlap-working-custody.py"))
archive_helper=runpy.run_path(str(ticket/"held-working-variant-custody-1231.py"))
pinned=source["pinned"]
input_sha="9408bd368f1a9ad2b7d0801fa65e4be4ebeaf775d783cefe24cd9f787c6c720c"
rows=json.loads(pinned(generated/"held-untracked-working-variants-1344.json",input_sha))["variants"]
wanted={row["path"]:row["working"] for row in rows}
if len(rows)!=204 or len(wanted)!=204 or any(not row["protected"] for row in rows):
    raise ValueError("unexpected held working scope")
vault=source["VAULT"]
prefix="g1-m12-20261227-"
root=Path.cwd()
pinned(root/".git/index",source["INDEX_SHA"])
copies=defaultdict(list)

def add(path,folder,blob,sha,executable):
    """🧷 Reuse only exact expected content and executable mode."""
    if path in wanted and blob and Path(blob).name==blob and [sha,executable]==[wanted[path][1],wanted[path][3]]:
        copies[path].append(folder/blob)

def stream(path):
    """📚 Read one private custody manifest as a stream."""
    with path.open(encoding="utf-8") as f:
        yield from map(json.loads,f)

for name in ("visible-delta-1238","working-variants-1231","working-overlaps-0947"):
    folder=vault/(prefix+name)
    for row in stream(folder/"working.jsonl"):
        saved=row.get("working") or {}
        if saved.get("kind")=="file" and saved.get("stable"):
            add(row["path"],folder/"files",saved["blob"],saved["sha256"],bool(saved["mode"]&0o100))
for folder in sorted((vault/(prefix+"untracked-0820")).iterdir()):
    if not folder.is_dir():
        continue
    for row in stream(folder/"manifest.jsonl"):
        if row.get("stable") and row.get("clone_sha256")==row.get("source_sha256"):
            add(row.get("path"),folder/"b",row.get("id"),row.get("clone_sha256"),bool(row["metadata"]["mode"]&0o100))
baseline=vault/(prefix+"visible")
metadata={row["path"]:row["metadata"] for row in stream(baseline/"manifest.jsonl") if row.get("path") in wanted and row.get("metadata") and not row.get("error")}
for row in stream(baseline/"verification.jsonl"):
    path=row.get("path")
    if row.get("ok") and path in metadata and row.get("clone_sha256")==row.get("source_sha256"):
        add(path,baseline/"b",row.get("id"),row.get("clone_sha256"),bool(metadata[path]["mode"]&0o100))

def exact(path,wanted):
    """🔐 Verify a stored physical blob before reusing its receipt."""
    try:
        fd=os.open(path,os.O_RDONLY|os.O_NOFOLLOW)
    except FileNotFoundError:
        return False
    try:
        before=os.fstat(fd)
        return stat.S_ISREG(before.st_mode) and before.st_size==wanted[2] and ops["hash_file"](fd)==wanted[1] and ops["identity"](os.fstat(fd))==ops["identity"](before)==ops["identity"](path.lstat())
    finally:
        os.close(fd)

existing={}
for path,expected in wanted.items():
    for blob in copies[path]:
        if exact(blob,expected):
            existing[path]=str(blob.relative_to(vault))
            break
remaining=[row for row in rows if row["path"] not in existing]
destination=vault/(prefix+"untracked-held-1345")
counts=Counter()
saved_bytes=0
if remaining:
    os.umask(0o077)
    destination.mkdir(mode=0o700)
    files=destination/"files"
    files.mkdir(mode=0o700)
    flags=os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW
    root_fd=os.open(root,flags)
    out_fd=os.open(files,flags)
    try:
        with (destination/"working.jsonl").open("x",encoding="utf-8") as ledger:
            for i,row in enumerate(remaining):
                path,expected=row["path"],row["working"]
                artifact=f"{i:04d}-{expected[1][:20]}"
                archive_helper["record"](ledger,{"phase":"intent","path":path,"artifact":artifact,"expected":expected})
                saved=ops["capture"](root_fd,out_fd,path,artifact,expected[2])
                acceptable=(saved.get("kind")=="file" and saved.get("stable") and saved.get("sha256")==expected[1]
                            and saved.get("bytes")==expected[2] and bool(saved["mode"]&0o100)==expected[3])
                status="verified" if acceptable else "deferred"
                counts[status]+=1
                if acceptable:
                    saved_bytes+=expected[2]
                archive_helper["record"](ledger,{"phase":"result","path":path,"artifact":artifact,"status":status,"working":saved})
        os.fsync(out_fd)
    finally:
        os.close(out_fd)
        os.close(root_fd)
    for folder in (destination,vault):
        fd=os.open(folder,flags)
        try:
            os.fsync(fd)
        finally:
            os.close(fd)
pinned(root/".git/index",source["INDEX_SHA"])
ledger=destination/"working.jsonl"
readback={"rows":len(rows),"priorVerified":len(existing),"newVerified":counts["verified"],"deferred":counts["deferred"],
          "newVerifiedBytes":saved_bytes,"ledgerSha256":hashlib.sha256(ledger.read_bytes()).hexdigest() if remaining else None}
out=generated/"held-untracked-custody-1345.json"
with out.open("x") as f:
    json.dump({**readback,"workingObservationSha256":input_sha,"existingCopies":existing},f,ensure_ascii=False)
print({**readback,"sha256":hashlib.sha256(out.read_bytes()).hexdigest()})
