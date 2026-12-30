"""📦 Check held-queue blob names and lengths with bounded metadata reads."""
import argparse
from collections import Counter
import errno
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import stat
import sys
import tempfile

OBSERVATION = Path(__file__).parent / "🗑️generated" / "queue-custody-0937"
STORE = Path("/Volumes/semio-store/v1/blobs")
PUTS_SHA256 = "653eaa2858e49e7726d4563d60e7dab6b27631ab4d0526f5acb008ef818e50d9"
BATCH = 512
DIGEST = re.compile(r"[0-9a-f]{64}")
STATUSES = {"present","size-mismatch","unsafe","missing","unstable","unreadable"}


def named(directory, name):
    """🔍 Observe a name without following a symbolic link."""
    try:
        return os.stat(name, dir_fd=directory, follow_symlinks=False)
    except FileNotFoundError:
        return None


def identity(value):
    """🪪 Capture the device, inode and entry type."""
    return value.st_dev, value.st_ino, stat.S_IFMT(value.st_mode)


def observe(directory, digest, size):
    """📏 Compare the queued length with a regular file at that exact name."""
    first = named(directory, digest)
    if first is None:
        return "missing" if named(directory, digest) is None else "unstable"
    if not stat.S_ISREG(first.st_mode):
        return "unsafe"
    if first.st_size == size:
        return "present"
    second = named(directory, digest)
    if second is None or identity(second) != identity(first) or first.st_size != second.st_size:
        return "unstable"
    return "size-mismatch"


def stable_file(value):
    """🧮 Pin identity and mutable file metadata across a streamed read."""
    return identity(value),value.st_size,value.st_mode,value.st_mtime_ns,value.st_ctime_ns


def verify_blob(directory,digest,size):
    """🔬 Hash exact queued bytes from a regular no-follow file descriptor."""
    try:
        fd=os.open(digest,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK,dir_fd=directory)
    except FileNotFoundError:
        return "missing" if named(directory,digest) is None else "unstable"
    except OSError as error:
        if error.errno==errno.ELOOP:
            return "unsafe"
        raise
    try:
        first=os.fstat(fd)
        if not stat.S_ISREG(first.st_mode):
            return "unsafe"
        witness=stable_file(first)
        if first.st_size!=size:
            last=named(directory,digest)
            return "size-mismatch" if last is not None and stable_file(last)==witness else "unstable"
        checked=hashlib.sha256()
        remaining=size
        next_notice=64*1024*1024
        while remaining:
            block=os.read(fd,min(1024*1024,remaining))
            if not block:
                return "unstable"
            checked.update(block)
            remaining-=len(block)
            if size-remaining>=next_notice:
                print(json.dumps({"blob":digest[:12],"checkedBytes":size-remaining,"expectedBytes":size}),flush=True)
                next_notice+=64*1024*1024
        if stable_file(os.fstat(fd))!=witness:
            return "unstable"
        last=named(directory,digest)
        if last is None or stable_file(last)!=witness:
            return "unstable"
        return "verified" if checked.hexdigest()==digest else "digest-mismatch"
    finally:
        os.close(fd)


def inspect_shard(basis, shard, rows, flags, read):
    """🗂️ Check the shard name, anchor it, then check its identity again."""
    before = named(basis, shard)
    if before is None:
        return dict.fromkeys((digest for digest,_ in rows),"missing" if named(basis, shard) is None else "unstable")
    if not stat.S_ISDIR(before.st_mode):
        return dict.fromkeys((digest for digest,_ in rows),"unsafe")
    directory = os.open(shard, flags, dir_fd=basis)
    try:
        actual = identity(os.fstat(directory))
        if actual != identity(before):
            return dict.fromkeys((digest for digest,_ in rows),"unstable")
        result = {}
        for digest, size in rows:
            try:
                result[digest] = read(directory, digest, size)
            except OSError:
                result[digest] = "unreadable"
        after = named(basis, shard)
        if after is None or identity(after) != actual:
            return dict.fromkeys(result,"unstable")
        return result
    finally:
        os.close(directory)


def inspect_batch(root, requests, read=observe):
    """🧷 Read each digest beneath a physical, descriptor-held store and shard."""
    entries = {}
    for digest, size in requests:
        if not DIGEST.fullmatch(digest) or type(size) is not int or size < 0:
            raise ValueError("invalid digest or length")
        entries.setdefault(digest[:2], []).append((digest, size))
    if os.stat not in os.supports_dir_fd or not all(hasattr(os, name) for name in ("O_DIRECTORY","O_NOFOLLOW")):
        raise OSError("descriptor-relative no-follow reads unavailable")
    flags = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW
    basis = os.open(root, flags)
    found = {}
    try:
        initial = identity(os.fstat(basis))
        for shard, rows in entries.items():
            try:
                found.update(inspect_shard(basis, shard, rows, flags, read))
            except OSError:
                found.update((digest,"unreadable") for digest,_ in rows)
        if identity(os.stat(root, follow_symlinks=False)) != initial:
            raise ValueError("store changed during observation")
    finally:
        os.close(basis)
    return [{"sha256":digest,"bytes":size,"status":found[digest]} for digest,size in requests]


def requirements():
    """📌 Read the digest-pinned required lengths derived from held generation 8997."""
    raw = (OBSERVATION / "puts.json").read_bytes()
    if hashlib.sha256(raw).hexdigest() != PUTS_SHA256:
        raise ValueError("unexpected held queue inventory")
    entries = [(digest,row["bytes"]) for digest,row in json.loads(raw).items()]
    if len(entries) != 40397 or sum(size for _,size in entries) != 3404569398:
        raise ValueError("unexpected held queue scope")
    return sorted(entries,key=lambda row:(-row[1],row[0]))


def save(target, rows):
    """🧾 Publish a complete local diagnostic batch without replacing a prior observation."""
    with tempfile.NamedTemporaryFile(dir=target.parent,prefix=".batch-",delete=False) as file:
        temporary = Path(file.name)
        try:
            file.write(json.dumps(rows,separators=(",",":")).encode())
            file.flush()
            os.fsync(file.fileno())
            file.close()
            os.link(temporary,target)
        finally:
            temporary.unlink(missing_ok=True)


def checked_rows(rows,scope,allowed):
    """🧾 Check a receipt against its exact selected lengths and decision vocabulary."""
    stats=Counter(row["status"] for row in rows)
    if [(row["sha256"],row["bytes"]) for row in rows]!=scope or not stats.keys()<=allowed:
        raise ValueError("receipt does not cover its pinned slice")
    return stats


def content_groups(scope):
    """🪜 Bound checkpoint groups by file count and total content size."""
    start=0
    size=0
    for index,(_,length) in enumerate(scope):
        if index>start and (index-start==16 or size+length>16*1024*1024):
            yield start,scope[start:index]
            start=index
            size=0
        size+=length
    if start<len(scope):
        yield start,scope[start:]


def resumable_content(output,index,scope,allowed):
    """💾 Commit small groups so cancellation retains verified source reads."""
    parts=output/"parts"
    parts.mkdir(exist_ok=True)
    records=[]
    for start,requests in content_groups(scope):
        part=parts/f"{index:03d}-{start:03d}.json"
        try:
            rows=json.loads(part.read_bytes())
        except FileNotFoundError:
            rows=inspect_batch(STORE,requests,verify_blob)
            checked_rows(rows,requests,allowed)
            save(part,rows)
            print(json.dumps({"batch":index,"checked":start+len(rows),"of":len(scope)}),flush=True)
        checked_rows(rows,requests,allowed)
        records.extend(rows)
    return records


class ScanDeadline(RuntimeError):
    """⌛ Abort the complete scan when its allotted observation window expires."""


def expire(*_):
    """⏳ Stop the observation while retaining completed batches."""
    raise ScanDeadline("held blob read deadline")


def main():
    """👁️ Reopen completed slices and inspect missing slices in a bounded window."""
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("start",type=int)
    parser.add_argument("count",type=int)
    parser.add_argument("--digest-order",action="store_true")
    parser.add_argument("--sha256",action="store_true")
    parser.add_argument("--seconds",type=int,default=180)
    args=parser.parse_args()
    start,count=args.start,args.count
    digest_order,verify=args.digest_order,args.sha256
    if not 1<=args.seconds<=900 or args.seconds>180 and (not verify or count!=1):
        parser.error("longer observations require one content batch")
    signal.alarm(args.seconds)
    allowed=STATUSES-{"present"}|{"verified","digest-mismatch"} if verify else STATUSES
    requested = requirements()
    if digest_order:
        requested.sort()
    limit = (len(requested)+BATCH-1)//BATCH
    if not (0 <= start < limit and 1 <= count <= limit):
        raise ValueError("invalid held blob batch range")
    mode="blob-sha256" if verify else "blob-presence"
    output=OBSERVATION/(mode+"-digest" if digest_order else mode)
    output.mkdir(exist_ok=True)
    for index in range(start,min(start+count,limit)):
        target = output / f"{index:03d}.json"
        scope = requested[index*BATCH:(index+1)*BATCH]
        try:
            rows = json.loads(target.read_bytes())
        except FileNotFoundError:
            rows=resumable_content(output,index,scope,allowed) if verify else inspect_batch(STORE,scope)
            save(target,rows)
        stats=checked_rows(rows,scope,allowed)
        print(json.dumps({"batch":index,"rows":len(rows),"status":stats,"bytes":sum(size for _,size in scope)}),flush=True)


if __name__ == "__main__":
    signal.signal(signal.SIGALRM,expire)
    try:
        main()
    except ScanDeadline as error:
        print(str(error),file=sys.stderr)
        raise SystemExit(75) from error
    finally:
        signal.alarm(0)
