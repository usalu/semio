import gzip
import json
import re
import sys
from pathlib import Path


def read_exact(stream, size):
    value = stream.read(size)
    if len(value) != size:
        raise ValueError("Truncated Wasm section")
    return value


def read_u32(stream, limit=5):
    value = 0
    for index in range(min(limit, 5)):
        byte = read_exact(stream, 1)[0]
        if index == 4 and byte > 15:
            break
        value |= (byte & 127) << (7 * index)
        if byte < 128:
            return value, index + 1
    raise ValueError("Invalid Wasm u32 field")


def inspect(path):
    custom = []
    raw_bytes = 8
    removable_bytes = 0
    opener = gzip.open if path.name.endswith(".gz.bin") else Path.open
    with opener(path, "rb") as stream:
        if read_exact(stream, raw_bytes)[:4] != b"\x00asm":
            raise ValueError("Not a Wasm binary")
        while section := stream.read(1):
            size, size_width = read_u32(stream)
            raw_bytes += 1 + size_width + size
            remaining = size
            if section == b"\x00":
                name_size, name_width = read_u32(stream, remaining)
                if name_size > min(size - name_width, 1 << 16):
                    raise ValueError("Wasm section name exceeds the inspection bound")
                name = read_exact(stream, name_size).decode("utf-8")
                remaining -= name_width + name_size
                custom.append({"name": name, "sectionBytes": size})
                if re.fullmatch(r"name|sourceMappingURL|external_debug_info|\.debug_.+", name):
                    removable_bytes += 1 + size_width + size
            while remaining:
                count = min(remaining, 1 << 16)
                read_exact(stream, count)
                remaining -= count
    return {"file": path.name, "onDiskBytes": path.stat().st_size, "rawBytes": raw_bytes,
            "debugBytes": removable_bytes, "customSections": custom}


for source in sys.argv[1:]:
    print(json.dumps(inspect(Path(source)), ensure_ascii=False))
