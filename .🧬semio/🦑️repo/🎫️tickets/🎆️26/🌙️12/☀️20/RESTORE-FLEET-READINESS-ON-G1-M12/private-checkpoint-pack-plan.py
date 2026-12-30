"""📦 Locate private checkpoint objects in stable local Git pack indexes."""

from collections import Counter
import hashlib
import json
import mmap
import os
from pathlib import Path
import re
import stat
import struct

TICKET = Path(__file__).resolve().parent
REPO = TICKET.parents[6]
OBJECTS = REPO/".git/objects"
INPUT = TICKET/"🗑️generated/private-checkpoint-delta-1205.json"
INPUT_SHA = "ebee719918e3b0aff19e2028b978e11a38bf2df0554c7b8174c8a7609a1f1ec7"
PACK_INDEX = re.compile(r"pack-[a-f0-9]{40}\.idx\Z")
MAGIC = b"\xfftOc\x00\x00\x00\x02"


def identity(info):
    """🔏 Include inode identity, size and mutation timestamps."""
    return [info.st_dev,info.st_ino,info.st_size,info.st_mtime_ns,info.st_ctime_ns]


def regular(path):
    """📌 Open only a real regular-file input without following symlinks."""
    fd = os.open(path, os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK)
    if not stat.S_ISREG(os.fstat(fd).st_mode):
        os.close(fd)
        raise ValueError(f"unowned input {path.name}")
    return os.fdopen(fd,"rb")


def match(index, wanted):
    """🌿 Binary-search Git's fanout ranges using its native SHA-1 object names."""
    magic = index[:8]
    if magic != MAGIC:
        raise ValueError("unsupported Git pack index version")
    fanout = struct.unpack_from(">256I",index,8)
    count = fanout[-1]
    if any(a>b for a,b in zip(fanout,fanout[1:])) or len(index)<1072+28*count:
        raise ValueError("invalid Git pack index fanout")
    view = memoryview(index)
    try:
        if hashlib.sha1(view[:-20]).digest()!=index[-20:]:
            raise ValueError("Git pack index checksum differs")
    finally:
        view.release()
    matches = set()
    for oid in wanted:
        low = fanout[oid[0]-1] if oid[0] else 0
        high = fanout[oid[0]]
        while low<high:
            mid = (low+high)//2
            at = 1032+20*mid
            full = index[at:at+20]
            if full==oid:
                matches.add(oid)
                break
            if full<oid:
                low=mid+1
            else:
                high=mid
    return matches


def pack_coverage(wanted):
    """📚 Bind index hits to pack filenames, trailers and stable descriptors."""
    indexes = sorted((p for p in (OBJECTS/"pack").iterdir() if PACK_INDEX.fullmatch(p.name)),
                     key=lambda p:p.with_suffix(".pack").lstat().st_size)
    if len(indexes)>32:
        raise ValueError("pack count outside audit budget")
    plan = []
    remaining = set(wanted)
    for path in indexes:
        pack_path = path.with_suffix(".pack")
        with regular(path) as file, regular(pack_path) as pack:
            idx_before = identity(os.fstat(file.fileno()))
            pack_before = identity(os.fstat(pack.fileno()))
            if idx_before[2]<1072 or pack_before[2]<32:
                raise ValueError("truncated pack member")
            pack.seek(-20,os.SEEK_END)
            tail = pack.read(20)
            with mmap.mmap(file.fileno(),0,access=mmap.ACCESS_READ) as index:
                if index[-40:-20]!=tail or path.stem!="pack-"+tail.hex():
                    raise ValueError("pack trailer does not match index name")
                hits = match(index,remaining)
            if (identity(path.lstat())!=idx_before or identity(os.fstat(file.fileno()))!=idx_before or
                    identity(pack_path.lstat())!=pack_before or identity(os.fstat(pack.fileno()))!=pack_before):
                raise ValueError("local pack membership changed while read")
        if hits:
            plan.append({"base":path.stem,"indexIdentity":idx_before,"packIdentity":pack_before,
                         "objects":[oid.hex() for oid in sorted(hits)]})
            remaining.difference_update(hits)
    return plan, remaining


def main():
    """🧾 Save exact coverage and keep uncovered objects explicit."""
    raw = INPUT.read_bytes()
    if hashlib.sha256(raw).hexdigest()!=INPUT_SHA:
        raise ValueError("checkpoint census differs")
    rows = json.loads(raw)["objects"]
    wanted = {bytes.fromhex(row["oid"]):row["type"] for row in rows}
    if len(wanted)!=len(rows) or any(len(oid)!=20 or kind not in ("blob","tree") for oid,kind in wanted.items()):
        raise ValueError("unexpected checkpoint object names")
    packs, remaining = pack_coverage(wanted)
    loose, absent = [], []
    for oid in sorted(remaining):
        key = oid.hex()
        path = OBJECTS/key[:2]/key[2:]
        try:
            with regular(path) as file:
                fingerprint = identity(os.fstat(file.fileno()))
                if identity(path.lstat())!=fingerprint:
                    raise ValueError("loose object changed")
                loose.append({"oid":key,"type":wanted[oid],"identity":fingerprint})
        except FileNotFoundError:
            absent.append({"oid":key,"type":wanted[oid]})
    receipt = {"version":1,"censusSha256":INPUT_SHA,"packs":packs,"loose":loose,"absent":absent}
    out = TICKET/"🗑️generated/private-checkpoint-pack-plan-1211.json"
    with out.open("x",encoding="utf-8") as file:
        json.dump(receipt,file,separators=(",",":"))
    print(json.dumps({"packCount":len(packs),"objectCounts":[len(row["objects"]) for row in packs],
                      "logicalPackBytes":sum(row["packIdentity"][2] for row in packs),
                      "looseCount":len(loose),"looseCompressedBytes":sum(row["identity"][2] for row in loose),
                      "absentCount":len(absent),"absentTypes":Counter(row["type"] for row in absent),
                      "receiptSha256":hashlib.sha256(out.read_bytes()).hexdigest()}))


if __name__ == "__main__":
    main()
