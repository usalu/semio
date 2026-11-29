"""🧳️ Measure compiler outputs retained by each verified Cargo test cohort."""
import json
from pathlib import Path
import sys
import gzip
import hashlib
import os
import shutil
from concurrent.futures import ThreadPoolExecutor
root=Path(__file__).resolve().parent/"🗑️generated/examples/b/debug/build"
index={}
for row in root.glob("*/*/fingerprint/*.json"):
    key=row.with_suffix("")
    if not key.exists():continue
    try:index[int.from_bytes(bytes.fromhex(key.read_text()),"little")]=row
    except ValueError:continue
def closure(rows):
    found=set()
    pending=list(rows)
    while pending:
        row=pending.pop()
        if row in found:continue
        found.add(row)
        for _,_,_,fingerprint in json.loads(row.read_text())["deps"]:
            if fingerprint in index:pending.append(index[fingerprint])
    return {row.parent.parent for row in found}
example=closure(root.glob("norm-example-acceptance/*/fingerprint/test-integration-test-en1991.json"))
ui=closure(list(root.glob("semio-s-artifact-norm-en1996-editor/*/fingerprint/test-lib*.json"))+list(root.glob("semio-s-artifact-norm-en1996-viewer/*/fingerprint/test-lib*.json")))
catalogue=closure(root.glob("semio-s-artifact-norm-en1996-masonry-catalogue/*/fingerprint/test-lib*.json"))
all_units={p.parent.parent for p in index.values()}
def bytes_of(units):
    return sum(file.stat().st_size for unit in units for file in (unit/"out").glob("*.rlib"))
if __name__=="__main__":
    for name,units in [("example",example),("ui-only",ui-example-catalogue),("catalogue-only",catalogue-example-ui),("orphaned versions",all_units-example-ui-catalogue)]:
        print(name,len(units),bytes_of(units)//1048576)

    if "--restore" in sys.argv:
        destination=root.parents[3]/"archived-cohort"
        for compressed in destination.rglob("*.rlib.gz"):
            target=root/compressed.relative_to(destination).with_suffix("")
            if target.exists():continue
            temporary=target.with_suffix(".restoring")
            with gzip.open(compressed,"rb") as saved, temporary.open("xb") as recovered:shutil.copyfileobj(saved,recovered)
            os.replace(temporary,target)
    if "--archive" in sys.argv:
        protected=example|closure(row for row in root.glob("semio-s-artifact-norm-*-model/*/fingerprint/lib*.json") if row.parent.parent not in ui|catalogue)
        names={unit.parent.name for unit in example}
        files=[f for unit in (ui|catalogue)-protected if unit.parent.name in names for f in (unit/"out").glob("*.rlib")]
        destination=root.parents[3]/"archived-cohort"
        def archive(f):
            before=f.stat()
            target=destination/f.relative_to(root).with_suffix(".rlib.gz")
            target.parent.mkdir(parents=True,exist_ok=True)
            dig=hashlib.sha256()
            with f.open("rb") as source,gzip.open(target,"wb",compresslevel=1) as compressed:
                while block:=source.read(1048576):
                    compressed.write(block)
                    dig.update(block)
            with gzip.open(target,"rb") as saved:
                if hashlib.file_digest(saved,"sha256").digest()!=dig.digest():raise ValueError(target)
            after=f.stat()
            if before.st_ino!=after.st_ino or before.st_mtime_ns!=after.st_mtime_ns:raise RuntimeError(f)
            f.unlink()
            return before.st_size-target.stat().st_size
        print("archiving",len(files),"complete compiler libraries",flush=True)
        with ThreadPoolExecutor(max_workers=2) as workers:print("reclaimed MiB",sum(workers.map(archive,files))//1048576,flush=True)
