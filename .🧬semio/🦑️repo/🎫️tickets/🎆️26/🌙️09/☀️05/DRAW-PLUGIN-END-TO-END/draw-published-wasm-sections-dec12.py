"""🧾 Reports section space in an already published WebAssembly core without changing its bytes."""

import hashlib
import json
import mmap
import sys
from pathlib import Path


def unsigned(data, offset, limit):
    value = 0
    for shift in range(0, 35, 7):
        assert offset < limit
        byte = data[offset]
        offset += 1
        value |= (byte & 127) << shift
        if not byte & 128:
            assert value <= 0xffffffff
            return value, offset
    raise ValueError("Unsigned section field overflow")


def sections(path):
    with path.open("rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as data:
        assert data[:8] == b"\x00asm\x01\x00\x00\x00"
        offset = 8
        selected = []
        while offset < len(data):
            start = offset
            kind, offset = data[offset], offset + 1
            size, offset = unsigned(data, offset, len(data))
            end = offset + size
            assert end <= len(data)
            name = None
            if kind == 0:
                name_length, name_offset = unsigned(data, offset, end)
                assert name_offset + name_length <= end
                name = data[name_offset:name_offset + name_length].decode("utf8")
            selected.append({"id": kind, "name": name, "bytes": end - start})
            offset = end
        assert sum(item["bytes"] for item in selected) + 8 == len(data)
        return {"extent": len(data), "sha256": hashlib.sha256(data).hexdigest(), "sections": selected}


for path in map(Path, sys.argv[1:]):
    print(json.dumps({"name": path.name, **sections(path)}, ensure_ascii=False))
