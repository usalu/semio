"""📦 Read back all cloned pack bytes under the machine capacity gate."""

import hashlib
import json
import os
from pathlib import Path
import runpy
import stat

TICKET = Path(__file__).resolve().parent
OLD = runpy.run_path(str(TICKET/"queue-private-ref-custody.py"))
CHECK = runpy.run_path(str(TICKET/"private-checkpoint-pack-plan.py"))
ROOT = OLD["VAULT"]/"g1-m12-20261227-private-checkpoint-packs-1212"
MANIFEST_SHA = "84bc4558009407b46c8d421d69834cdfbd45badfb8132ceb223b73cdccc9f5c0"


def readback(path, expected):
    """🔏 Hash every byte and check Git's trailer on the stable cloned inode."""
    total = 0
    git_hash = hashlib.sha1()
    physical = hashlib.sha256()
    step = 1024**3
    with CHECK["regular"](path) as file:
        observed = os.fstat(file.fileno())
        if CHECK["identity"](observed)!=expected or stat.S_IMODE(observed.st_mode)!=0o600 or observed.st_uid!=os.getuid():
            raise ValueError(f"unowned or changed archive member {path.name}")
        remaining = observed.st_size-20
        while remaining:
            block = file.read(min(4*1024**2,remaining))
            if not block:
                raise ValueError(f"truncated archive member {path.name}")
            git_hash.update(block)
            physical.update(block)
            remaining-=len(block)
            total+=len(block)
            if path.suffix==".pack" and total>=step:
                print(json.dumps({"archiveMember":path.name,"readBytes":total,"totalBytes":observed.st_size}),flush=True)
                step+=1024**3
        trailer = file.read(20)
        if trailer!=git_hash.digest() or file.read(1):
            raise ValueError(f"archive Git checksum differs {path.name}")
        if path.suffix==".pack" and path.stem!="pack-"+trailer.hex():
            raise ValueError("archive pack trailer and name disagree")
        if CHECK["identity"](os.fstat(file.fileno()))!=expected or CHECK["identity"](path.lstat())!=expected:
            raise ValueError(f"clone changed during verification {path.name}")
        physical.update(trailer)
    return {"name":path.name,"bytes":total+20,"sha256":physical.hexdigest(),"gitTrailer":trailer.hex()}


def main():
    """🧾 Publish the private readback receipt only after every clone checks out."""
    raw = OLD["ref_bytes"](ROOT,"manifest.json",32768)
    if hashlib.sha256(raw).hexdigest()!=MANIFEST_SHA:
        raise ValueError("private clone receipt differs")
    rows = json.loads(raw)["files"]
    if len(rows)!=4 or {Path(row["name"]).suffix for row in rows}!={".pack",".idx"}:
        raise ValueError("unexpected cloned pack set")
    checked=[]
    for row in rows:
        name=row["name"]
        if not CHECK["PACK_INDEX"].fullmatch(Path(name).with_suffix(".idx").name) or Path(name).name!=name:
            raise ValueError("invalid clone member name")
        checked.append(readback(ROOT/"objects/pack"/name,row["cloneIdentity"]))
    result = {"version":1,"custodyReceiptSha256":MANIFEST_SHA,"wholePackReadback":True,"files":checked}
    encoded=json.dumps(result,separators=(",",":")).encode()
    OLD["write_private"](ROOT/"readback.json",encoded)
    fd=os.open(ROOT,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)
    print(json.dumps({"verifiedFiles":len(checked),"bytes":sum(row["bytes"] for row in checked),
                      "readbackSha256":hashlib.sha256(encoded).hexdigest()}))


if __name__=="__main__":
    main()
