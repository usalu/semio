"""🔒 Preserve the working variants of held-queue and staged-index overlaps."""
from collections import Counter
import ctypes
import errno
import hashlib
import json
import os
from pathlib import Path
import runpy
import stat
import sys

TICKET=Path(__file__).parent
SOURCE=TICKET/"🗑️generated/queue-custody-0937/staged-overlaps.jsonl"
MAX_FILE=64*1024*1024
MAX_BATCH=256*1024*1024
COW=getattr(ctypes.CDLL(None,use_errno=True),"fclonefileat",None)
if COW is not None:
    COW.argtypes=[ctypes.c_int,ctypes.c_int,ctypes.c_char_p,ctypes.c_uint32]
    COW.restype=ctypes.c_int


def identity(info):
    """🪪 Identify one physical file and the observed version of its metadata."""
    return info.st_dev,info.st_ino,info.st_mode,info.st_size,info.st_mtime_ns,info.st_ctime_ns


def hash_file(fd):
    """🔏 Hash from byte zero on a caller-owned regular file descriptor."""
    os.lseek(fd,0,os.SEEK_SET)
    digest=hashlib.sha256()
    remaining=os.fstat(fd).st_size
    while remaining:
        block=os.read(fd,min(65536,remaining))
        if not block: raise ValueError("short custody file")
        digest.update(block); remaining-=len(block)
    if os.read(fd,1): raise ValueError("unexpected custody tail")
    return digest.hexdigest()


def parent_of(root_fd,path):
    """🧭 Resolve only physical directory components below the checkout."""
    parts=path.split("/")
    if any(part in ("",".","..",".git") or "\0" in part for part in parts):
        raise ValueError("unsafe or private path")
    dirs=[]
    try:
        for part in parts[:-1]:
            parent=dirs[-1][0] if dirs else root_fd
            fd=os.open(part,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW,dir_fd=parent)
            dirs.append((fd,parent,part))
        return dirs,dirs[-1][0] if dirs else root_fd,parts[-1]
    except BaseException:
        for fd,_,_ in reversed(dirs): os.close(fd)
        raise


def stable_dirs(dirs):
    """🧱 Refuse observed physical ancestor substitutions."""
    for fd,parent,part in dirs:
        opened=os.fstat(fd); named=os.stat(part,dir_fd=parent,follow_symlinks=False)
        if not stat.S_ISDIR(named.st_mode) or (opened.st_dev,opened.st_ino)!=(named.st_dev,named.st_ino):
            return False
    return True


def capture_file(src_fd,out_fd,name,size):
    """📦 Capture the open inode on APFS or use a bounded exclusive stream copy."""
    if COW is not None:
        if COW(src_fd,out_fd,os.fsencode(name),0)==0: return "clone"
        problem=ctypes.get_errno()
        if problem not in (errno.ENOTSUP,errno.EXDEV,errno.ENOSYS):
            raise OSError(problem,os.strerror(problem))
    os.lseek(src_fd,0,os.SEEK_SET)
    fd=os.open(name,os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600,dir_fd=out_fd)
    with os.fdopen(fd,"wb") as target:
        remaining=size
        while remaining:
            block=os.read(src_fd,min(65536,remaining))
            if not block: raise ValueError("short working source")
            target.write(block); remaining-=len(block)
        target.flush(); os.fsync(target.fileno())
    return "copy"


def capture(root_fd,out_fd,path,name,remaining):
    """📍 Save working bytes without replacing even a concurrently edited source."""
    try: dirs,parent,leaf=parent_of(root_fd,path)
    except FileNotFoundError: return {"kind":"absent","stable":True}
    try:
        try: before=os.stat(leaf,dir_fd=parent,follow_symlinks=False)
        except FileNotFoundError: return {"kind":"absent","stable":stable_dirs(dirs)}
        hint={"mode":stat.S_IMODE(before.st_mode),"bytes":before.st_size}
        if stat.S_ISLNK(before.st_mode):
            target=os.readlink(leaf,dir_fd=parent)
            after=os.stat(leaf,dir_fd=parent,follow_symlinks=False)
            return {**hint,"kind":"link","target":target,"stable":identity(before)==identity(after) and stable_dirs(dirs)}
        if not stat.S_ISREG(before.st_mode):
            return {**hint,"kind":"non-regular","stable":False}
        if before.st_size>min(MAX_FILE,remaining):
            return {**hint,"kind":"byte-limit","stable":False}
        src_fd=os.open(leaf,os.O_RDONLY|os.O_NOFOLLOW|getattr(os,"O_NONBLOCK",0),dir_fd=parent)
        try:
            if identity(os.fstat(src_fd))!=identity(before):
                return {**hint,"kind":"source-race","stable":False}
            mode=capture_file(src_fd,out_fd,name,before.st_size)
            dst_fd=os.open(name,os.O_RDONLY|os.O_NOFOLLOW,dir_fd=out_fd)
            try:
                saved=os.fstat(dst_fd)
                if not stat.S_ISREG(saved.st_mode) or saved.st_size!=before.st_size or (saved.st_dev,saved.st_ino)==(before.st_dev,before.st_ino):
                    raise ValueError("unexpected archived inode")
                os.fchmod(dst_fd,0o600)
                archived=hash_file(dst_fd)
                os.fsync(dst_fd)
            finally: os.close(dst_fd)
            source_hash=hash_file(src_fd)
            try: after=os.stat(leaf,dir_fd=parent,follow_symlinks=False)
            except FileNotFoundError: after=None
            complete=after is not None and identity(before)==identity(after)==identity(os.fstat(src_fd)) and source_hash==archived and stable_dirs(dirs)
            return {**hint,"kind":"file","method":mode,"blob":name,"sha256":archived,"stable":complete}
        finally: os.close(src_fd)
    finally:
        for fd,_,_ in reversed(dirs): os.close(fd)


def compare(working,row,staged):
    """⚖️ Classify content and executable agreement without selecting a winner."""
    if not working["stable"]: return "unverified"
    if working["kind"]=="absent":
        same_stage=row["stagedMode"]=="000000"
        same_queue=row["operation"][0]=="delete"
    elif working["kind"]=="file":
        operation=row["operation"]; executable=bool(working["mode"]&0o100)
        same_stage=staged==working["sha256"] and row["stagedMode"]==("100755" if executable else "100644")
        same_queue=operation[0]=="put" and [working["sha256"],working["bytes"],executable]==operation[1:]
    else: return "working-non-file"
    if same_queue and same_stage:return "both"
    if same_stage:return "staged-only"
    if same_queue:return "queued-only"
    return "distinct"


def main():
    """🧾 Capture the complete bounded scope and write private recovery evidence."""
    root,output=map(Path,sys.argv[1:])
    with SOURCE.open() as stream: rows=list(map(json.loads,stream))
    if len(rows)!=906 or len({row["path"] for row in rows})!=906:
        raise ValueError("unexpected overlap inventory")
    loader=runpy.run_path(str(TICKET/"queue-staged-custody.py"))
    objects=list(dict.fromkeys(row["stagedOid"].encode() for row in rows if row["stagedMode"] in ("100644","100755")))
    staged=loader["hashes"](objects)
    output.mkdir(mode=0o700)
    blobs=output/"blobs"; blobs.mkdir(mode=0o700)
    classes,methods,relations=Counter(),Counter(),Counter()
    size=0
    root_fd=os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    out_fd=os.open(blobs,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try:
        with (output/"working.jsonl").open("x") as evidence:
            for index,row in enumerate(rows):
                try: current=capture(root_fd,out_fd,row["path"],f"{index:05d}",MAX_BATCH-size)
                except (OSError,ValueError) as error:
                    current={"kind":"capture-error","stable":False,"reason":getattr(error,"errno",None) or type(error).__name__}
                if current["kind"]=="file":
                    size+=current["bytes"];methods[current["method"]]+=1
                classes[current["kind"]]+=1
                relation=compare(current,row,staged.get(row["stagedOid"]))
                relations[relation]+=1
                evidence.write(json.dumps({**row,"stagedSha256":staged.get(row["stagedOid"]),"working":current,"relation":relation},ensure_ascii=False)+"\n")
            evidence.flush()
            os.fsync(evidence.fileno())
        os.fsync(out_fd)
    finally:
        os.close(out_fd)
        os.close(root_fd)
    receipt={"rows":len(rows),"classes":dict(classes),"methods":dict(methods),"relations":dict(relations),"fileBytes":size,"verifiedStagedBlobs":len(staged)}
    with (output/"summary.json").open("x") as f:
        json.dump(receipt,f,indent=2);f.flush();os.fsync(f.fileno())
    for directory in (output,output.parent):
        fd=os.open(directory,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
        try: os.fsync(fd)
        finally: os.close(fd)
    print(json.dumps(receipt))


if __name__=="__main__":
    main()
