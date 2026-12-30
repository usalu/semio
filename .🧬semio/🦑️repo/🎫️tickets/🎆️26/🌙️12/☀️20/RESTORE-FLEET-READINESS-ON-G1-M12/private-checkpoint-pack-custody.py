"""📦 Preserve verified Git packs by exclusive descriptor-based copy-on-write cloning."""

import ctypes
import hashlib
import json
import mmap
import os
from pathlib import Path
import runpy
import stat

TICKET = Path(__file__).resolve().parent
REPO = TICKET.parents[6]
CHECK = runpy.run_path(str(TICKET/"private-checkpoint-pack-plan.py"))
CUSTODY = runpy.run_path(str(TICKET/"queue-private-ref-custody.py"))
PLAN = TICKET/"🗑️generated/private-checkpoint-pack-plan-1211.json"
PLAN_SHA = "ba2723282ae7be1feac43de196f18af28a39a9c7b923a0681409fd640c1de41c"
DESTINATION = CUSTODY["VAULT"]/"g1-m12-20261227-private-checkpoint-packs-1212"
FLAGS = os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW


def free_bytes(path):
    """💽 Measure the current allocation volume for the custody observation."""
    info = os.statvfs(path)
    return info.f_bavail*info.f_frsize


def clone_one(clone, source, directory, name, expected):
    """🪪 Keep source and clone inode identities separate and verify the source precondition."""
    with CHECK["regular"](source) as original:
        source_fd = original.fileno()
        identity = CHECK["identity"]
        if identity(os.fstat(source_fd)) != expected or identity(source.lstat()) != expected:
            raise ValueError(f"source changed before clone {name}")
        if clone(source_fd,directory,os.fsencode(name),0)!=0:
            raise OSError(ctypes.get_errno(),"exclusive copy-on-write clone failed",name)
        with os.fdopen(os.open(name,os.O_RDONLY|os.O_NOFOLLOW,dir_fd=directory),"rb") as copy:
            fd = copy.fileno()
            made = os.fstat(fd)
            if (not stat.S_ISREG(made.st_mode) or made.st_dev!=expected[0] or made.st_ino==expected[1] or
                    made.st_size!=expected[2] or made.st_uid!=os.getuid() or made.st_nlink!=1):
                raise ValueError(f"clone did not create an independent same-volume inode {name}")
            os.fchmod(fd,0o600)
            os.fsync(fd)
            final = identity(os.fstat(fd))
            if identity(os.stat(name,dir_fd=directory,follow_symlinks=False))!=final:
                raise ValueError(f"clone entry changed {name}")
        if identity(os.fstat(source_fd))!=expected or identity(source.lstat())!=expected:
            raise ValueError(f"source changed during clone {name}")
    return {"name":name,"sourceIdentity":expected,"cloneIdentity":final}


def verify_indexes(plan, output):
    """🔍 Independently confirm claimed object membership on the cloned pack files."""
    total = set()
    for row in plan["packs"]:
        wanted = {bytes.fromhex(oid) for oid in row["objects"]}
        if total & wanted:
            raise ValueError("coverage was duplicated")
        base = row["base"]
        with CHECK["regular"](output/(base+".idx")) as idx, CHECK["regular"](output/(base+".pack")) as pack:
            pack.seek(-20,os.SEEK_END)
            tail = pack.read(20)
            with mmap.mmap(idx.fileno(),0,access=mmap.ACCESS_READ) as index:
                if index[-40:-20]!=tail or base!="pack-"+tail.hex() or CHECK["match"](index,wanted)!=wanted:
                    raise ValueError("cloned index did not confirm exact membership")
        total.update(wanted)
    return len(total)


def main():
    """🔒 Create a new scoped archive; unsupported filesystems never fall back to a full copy."""
    clone = getattr(ctypes.CDLL(None,use_errno=True),"fclonefileat",None)
    if clone is None:
        raise OSError("descriptor-based copy-on-write cloning is unavailable")
    clone.argtypes = [ctypes.c_int,ctypes.c_int,ctypes.c_char_p,ctypes.c_uint32]
    clone.restype = ctypes.c_int
    raw = PLAN.read_bytes()
    if hashlib.sha256(raw).hexdigest()!=PLAN_SHA:
        raise ValueError("private checkpoint pack plan differs")
    plan = json.loads(raw)
    if plan["absent"] or plan["loose"] or len(plan["packs"])!=2:
        raise ValueError("scope differs from the reviewed two-pack custody")
    source = REPO/".git/objects/pack"
    vault = CUSTODY["VAULT"]
    if vault.is_symlink() or source.stat().st_dev!=vault.stat().st_dev:
        raise ValueError("source and owner vault require the same physical volume")
    free_before = free_bytes(vault)
    DESTINATION.mkdir(mode=0o700)
    objects = DESTINATION/"objects"
    objects.mkdir(mode=0o700)
    pack_dir = objects/"pack"
    pack_dir.mkdir(mode=0o700)
    directory = os.open(pack_dir,FLAGS)
    saved = []
    try:
        for row in plan["packs"]:
            base=row["base"]
            if not CHECK["PACK_INDEX"].fullmatch(base+".idx"):
                raise ValueError("pack member name is not canonical")
            for suffix, key in ((".pack","packIdentity"),(".idx","indexIdentity")):
                name=base+suffix
                saved.append(clone_one(clone,source/name,directory,name,row[key]))
        os.fsync(directory)
    finally:
        os.close(directory)
    count=verify_indexes(plan,pack_dir)
    if count!=96262:
        raise ValueError("unexpected indexed checkpoint membership")
    receipt = {"version":1,"planSha256":PLAN_SHA,"method":"exclusive-fclonefileat",
               "verifiedIndexedObjects":count,"files":saved,"wholePackReadback":False,
               "freeBefore":free_before,"freeAfter":free_bytes(vault)}
    data=json.dumps(receipt,separators=(",",":")).encode()
    CUSTODY["write_private"](DESTINATION/"manifest.json",data)
    for path in (objects,DESTINATION,vault):
        fd=os.open(path,FLAGS)
        try:
            os.fsync(fd)
        finally:
            os.close(fd)
    print(json.dumps({"directory":str(DESTINATION),"verifiedIndexedObjects":count,"clonedFiles":len(saved),
                      "logicalBytes":sum(row["sourceIdentity"][2] for row in saved),"freeBefore":receipt["freeBefore"],
                      "freeAfter":receipt["freeAfter"],"receiptSha256":hashlib.sha256(data).hexdigest()}))


if __name__ == "__main__":
    main()
