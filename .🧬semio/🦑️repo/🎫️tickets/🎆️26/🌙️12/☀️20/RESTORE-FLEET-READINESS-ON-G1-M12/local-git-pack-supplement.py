"""📦 Supplement checkpoint custody with the remaining local immutable Git packs."""

import ctypes
import hashlib
import json
import os
from pathlib import Path
import runpy

TICKET=Path(__file__).resolve().parent
CLONE=runpy.run_path(str(TICKET/"private-checkpoint-pack-custody.py"))
VERIFY=runpy.run_path(str(TICKET/"private-checkpoint-pack-readback.py"))
CUSTODY=CLONE["CUSTODY"]
CHECK=CLONE["CHECK"]
VAULT=CUSTODY["VAULT"]
PREVIOUS=CLONE["DESTINATION"]
DEST=VAULT/"g1-m12-20261227-local-git-pack-supplement-1225"
SOURCE=CLONE["REPO"]/".git/objects/pack"
PREVIOUS_SHA="84bc4558009407b46c8d421d69834cdfbd45badfb8132ceb223b73cdccc9f5c0"


def members():
    """📌 Inventory the exact complementary pack and index pairs."""
    raw=CUSTODY["ref_bytes"](PREVIOUS,"manifest.json",32768)
    if hashlib.sha256(raw).hexdigest()!=PREVIOUS_SHA:
        raise ValueError("the primary pack custody receipt differs")
    archived={Path(row["name"]).stem for row in json.loads(raw)["files"]}
    paths=sorted(path for path in SOURCE.glob("pack-*.idx") if path.stem not in archived)
    found={}
    for index in paths:
        if not CHECK["PACK_INDEX"].fullmatch(index.name):
            raise ValueError("invalid index name")
        pack=index.with_suffix(".pack")
        for path in (pack,index):
            with CHECK["regular"](path) as source:
                observed=CHECK["identity"](os.fstat(source.fileno()))
                if CHECK["identity"](path.lstat())!=observed:
                    raise ValueError("local pack membership moved")
                found[path.name]=observed
    if len(found)!=10 or sum(row[2] for row in found.values())!=277797149:
        raise ValueError("complementary pack inventory changed")
    found_packs={path.stem for path in SOURCE.glob("pack-*.pack")}
    if found_packs!=archived|{path.stem for path in paths}:
        raise ValueError("a local pack lacks its matching index")
    return found


def main():
    """🔒 Clone and rehash the remaining pack set without touching original Git files."""
    clone=getattr(ctypes.CDLL(None,use_errno=True),"fclonefileat",None)
    if clone is None:
        raise OSError("descriptor-based copy-on-write cloning unavailable")
    clone.argtypes=[ctypes.c_int,ctypes.c_int,ctypes.c_char_p,ctypes.c_uint32]
    clone.restype=ctypes.c_int
    if VAULT.is_symlink() or SOURCE.stat().st_dev!=VAULT.stat().st_dev:
        raise ValueError("private archive requires the same physical volume")
    inventory=members()
    free_before=CLONE["free_bytes"](VAULT)
    DEST.mkdir(mode=0o700)
    objects=DEST/"objects"
    objects.mkdir(mode=0o700)
    pack_dir=objects/"pack"
    pack_dir.mkdir(mode=0o700)
    fd=os.open(pack_dir,CLONE["FLAGS"])
    try:
        archived=[CLONE["clone_one"](clone,SOURCE/name,fd,name,item) for name,item in inventory.items()]
        os.fsync(fd)
    finally:
        os.close(fd)
    if members()!=inventory:
        raise ValueError("local pack set changed during clone")
    reads=[VERIFY["readback"](pack_dir/row["name"],row["cloneIdentity"]) for row in archived]
    trailers={Path(row["name"]).stem:row["gitTrailer"] for row in reads if row["name"].endswith(".pack")}
    for row in reads:
        if row["name"].endswith(".idx"):
            with CHECK["regular"](pack_dir/row["name"]) as index:
                index.seek(-40,os.SEEK_END)
                if index.read(20).hex()!=trailers[Path(row["name"]).stem]:
                    raise ValueError("complementary pack and index do not match")
    receipt={"version":1,"priorPackReceiptSha256":PREVIOUS_SHA,"method":"exclusive-fclonefileat",
             "wholePackReadback":True,"bytesBefore":free_before,"bytesAfter":CLONE["free_bytes"](VAULT),
             "clones":archived,"verified":reads}
    raw=json.dumps(receipt,separators=(",",":")).encode()
    CUSTODY["write_private"](DEST/"manifest.json",raw)
    for path in (objects,DEST,VAULT):
        fd=os.open(path,CLONE["FLAGS"])
        try:
            os.fsync(fd)
        finally:
            os.close(fd)
    print(json.dumps({"directory":str(DEST),"verifiedFiles":len(reads),"bytes":sum(row["bytes"] for row in reads),
                      "freeBefore":free_before,"freeAfter":receipt["bytesAfter"],"receiptSha256":hashlib.sha256(raw).hexdigest()}))


if __name__=="__main__":
    main()
