"""🔒 Preserve the exact bytes of private refs named in the held queue."""

from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import sys

TICKET = Path(__file__).parent
VAULT = Path.home()/".local/share/semio/replica-recovery"
PREFIXES = (".git/refs/codex/turn-diffs/checkpoints/",".git/refs/copilot/checkpoints/")
OID = re.compile(rb"[0-9a-f]{40}\n\Z")
DIGEST = re.compile(r"[0-9a-f]{64}\Z")


def identity(info):
    """🔏 Identify an unchanged opened regular file."""
    return info.st_dev,info.st_ino,info.st_mode,info.st_size,info.st_mtime_ns,info.st_ctime_ns


def ref_bytes(root, relative, maximum=4096):
    """📌 Read one bounded regular file below a descriptor-held physical root."""
    parts=relative.split("/")
    if any(part in ("",".","..") or "\0" in part for part in parts):
        raise ValueError("unsafe ref path")
    dirs=[]
    try:
        dirs.append(os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW))
        for part in parts[:-1]:
            dirs.append(os.open(part,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW,dir_fd=dirs[-1]))
        fd=os.open(parts[-1],os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK,dir_fd=dirs[-1])
        try:
            before=os.fstat(fd)
            if not stat.S_ISREG(before.st_mode) or not 0<=before.st_size<=maximum:
                raise ValueError("unexpected private ref file type or length")
            raw=bytearray()
            while len(raw)<before.st_size:
                block=os.read(fd,min(65536,before.st_size-len(raw)))
                if not block: raise ValueError("short custody source read")
                raw.extend(block)
            raw=bytes(raw)
            if len(raw)!=before.st_size or identity(before)!=identity(os.fstat(fd)) or identity(before)!=identity(os.stat(parts[-1],dir_fd=dirs[-1],follow_symlinks=False)):
                raise ValueError("private ref changed during read")
            return raw
        finally:
            os.close(fd)
    except FileNotFoundError:
        return None
    finally:
        for fd in reversed(dirs):
            os.close(fd)


def sha(data):
    """🧮 Compute the content-addressed expected digest."""
    return hashlib.sha256(data).hexdigest()


def write_private(path,data):
    """🔐 Create an exclusive, private, digest-verified custody file."""
    fd=os.open(path,os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600)
    with os.fdopen(fd,"wb") as stream:
        stream.write(data)
        stream.flush()
        os.fsync(stream.fileno())
    if path.read_bytes()!=data:
        raise ValueError("custody readback differs")


def main():
    """📦 Capture local variants and exact historical queued bytes without modifying sources."""
    queue=TICKET/"🗑️generated/queue-custody-0937/rows.jsonl"
    store=Path("/Volumes/semio-store/v1/blobs")
    with queue.open() as stream:
        rows=[row for row in map(json.loads,stream) if row["origin"]=="g1-m12"]
    if len(rows)!=17 or len({row["path"] for row in rows})!=17:
        raise ValueError("unexpected g1-m12 queued scope")
    result=[]
    captured={}
    counts=Counter()
    for row in rows:
        path,op=row["path"],row["operation"]
        if not path.startswith(PREFIXES) or op[0]!="put" or op[2]!=41 or DIGEST.fullmatch(op[1]) is None:
            raise ValueError("unexpected queued ref row")
        digest=op[1]
        local=ref_bytes(Path.cwd(),path)
        blob=ref_bytes(store,digest[:2]+"/"+digest)
        local_sha=sha(local) if local is not None else None
        if blob is not None and (len(blob)!=op[2] or sha(blob)!=digest or OID.fullmatch(blob) is None):
            raise ValueError("queue content-addressed bytes failed verification")
        for raw in (local,blob):
            if raw is not None:
                captured[sha(raw)]=raw
        counts["locallyPresent" if local is not None else "locallyMissing"]+=1
        counts["localMatches" if local_sha==digest else "localDiffersOrMissing"]+=1
        counts["storeVerified" if blob is not None else "storeMissing"]+=1
        counts["exactQueuedBytesCaptured"]+=digest in captured
        result.append({"path":path,"hlc":row["hlc"],"queuedSha256":digest,"localSha256":local_sha,"storeVerified":blob is not None})
    vault=VAULT/"g1-m12-20261227-queued-private-refs-0938"
    vault.mkdir(mode=0o700)
    for digest,raw in captured.items():
        write_private(vault/digest,raw)
    write_private(vault/"manifest.json",json.dumps(result,ensure_ascii=False,indent=2).encode())
    fd=os.open(vault,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try: os.fsync(fd)
    finally: os.close(fd)
    fd=os.open(VAULT,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try: os.fsync(fd)
    finally: os.close(fd)
    print(json.dumps({"rows":len(rows),"uniqueBlobCopies":len(captured),"bytes":sum(map(len,captured.values())),"counts":dict(counts),"vault":str(vault)}))


if __name__=="__main__":
    main()
