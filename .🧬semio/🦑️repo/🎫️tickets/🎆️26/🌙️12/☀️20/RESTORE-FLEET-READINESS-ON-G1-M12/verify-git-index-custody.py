"""🗃️ Compare stage entries and extensions in two preserved version-two Git indexes."""

from collections import Counter
import hashlib
import json
import mmap
import os
from pathlib import Path
import struct
import sys

HEADER = struct.Struct(">4sII")
ENTRY = struct.Struct(">10I20sH")
EXTENSION = struct.Struct(">4sI")


def index(path):
    """🔐 Parse a checksum-verified SHA-1 version-two index without writing it."""
    with path.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
        if len(data) < HEADER.size + 20:
            raise ValueError("truncated index")
        signature, version, count = HEADER.unpack_from(data, 0)
        if signature != b"DIRC" or version != 2:
            raise ValueError("only a version-two index is supported")
        end = len(data) - 20
        view = memoryview(data)
        try:
            if hashlib.sha1(view[:end]).digest() != data[end:]:
                raise ValueError("Git index checksum does not match")
        finally:
            view.release()
        offset = HEADER.size
        previous = None
        for _ in range(count):
            if offset + ENTRY.size > end:
                raise ValueError("truncated index entry")
            entry = ENTRY.unpack_from(data, offset)
            flags = entry[-1]
            if flags & 0x4000:
                raise ValueError("unexpected extended flags in version-two index")
            start = offset + ENTRY.size
            finish = data.find(b"\0", start, end)
            if finish < 0:
                raise ValueError("unterminated index path")
            if min(finish - start, 0xfff) != flags & 0xfff:
                raise ValueError("index path length does not match flags")
            padded = (finish - offset + 8) // 8 * 8 + offset
            if padded > end or any(data[finish:padded]):
                raise ValueError("invalid index entry padding")
            key = data[start:finish], flags >> 12 & 3
            if previous is not None and key <= previous:
                raise ValueError("unexpected index entry ordering")
            yield key, entry[6], entry[-2], flags & 0x8000, entry[:6] + entry[7:10]
            previous = key
            offset = padded
        extensions = {}
        while offset < end:
            if offset + EXTENSION.size > end:
                raise ValueError("incomplete index extension")
            name, size = EXTENSION.unpack_from(data, offset)
            offset += EXTENSION.size
            if offset + size > end:
                raise ValueError("invalid index extension length")
            key = name.decode("ascii")
            if not key[0].isupper() or key in extensions:
                raise ValueError("unsupported required or duplicate index extension")
            extensions[key] = {"size": size, "sha256": hashlib.sha256(data[offset:offset+size]).hexdigest()}
            offset += size
        return extensions


def advance(source):
    """🔁 Finish parsing extension metadata after emitting the last staged entry."""
    try:
        return next(source), None
    except StopIteration as end:
        return None, end.value


def compare(old, new):
    """📋 Count staged-content changes separately from metadata and extension changes."""
    left, right = index(old), index(new)
    a, ea = advance(left)
    b, eb = advance(right)
    counts = Counter()
    samples = []
    while a is not None or b is not None:
        if b is None or a is not None and a[0] < b[0]:
            key, outcome = a[0], "removed"
            a, ea = advance(left)
        elif a is None or b[0] < a[0]:
            key, outcome = b[0], "added"
            b, eb = advance(right)
        else:
            assert a is not None and b is not None
            key, outcome = a[0], "sameStagedContent"
            if a[1:3] != b[1:3]:
                outcome = "changedStagedContent"
            counts["changedAssumeValid"] += a[3] != b[3]
            counts["changedStatFields"] += a[4] != b[4]
            a, ea = advance(left)
            b, eb = advance(right)
        counts[outcome] += 1
        if outcome != "sameStagedContent" and len(samples) < 30:
            samples.append({"path": os.fsdecode(key[0]), "stage": key[1], "outcome": outcome})
    return {"counts": dict(counts), "samples": samples, "oldExtensions": ea, "newExtensions": eb}


if __name__ == "__main__":
    print(json.dumps(compare(Path(sys.argv[1]), Path(sys.argv[2]))))
