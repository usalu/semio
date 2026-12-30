"""📐️ Inspect core WebAssembly section footprint while streaming sealed Pages assets."""
import gzip
import json
from pathlib import Path
import sys

def number(source):
    """🔢️ Decode one bounded WebAssembly u32."""
    result = 0
    for shift in range(0, 35, 7):
        byte = source.read(1)
        if not byte:
            raise ValueError("truncated section length")
        result |= (byte[0] & 127) << shift
        if byte[0] < 128:
            if result > 0xffffffff:
                raise ValueError("section length exceeds u32")
            return result
    raise ValueError("invalid section length")

def inspect(path):
    """📦️ Enumerate physical section spans without reading function or data bodies into memory."""
    rows = []
    compressed = path.name.endswith(".gz.bin")
    with (gzip.open(path, "rb") if compressed else path.open("rb")) as source:
        if source.read(8) != b"\x00asm\x01\x00\x00\x00":
            raise ValueError("expected a core Wasm module")
        while kind := source.read(1):
            size = number(source)
            start = source.tell()
            row = {"id": kind[0], "payloadBytes": size}
            if kind[0] == 0:
                name_size = number(source)
                if name_size > 256 or name_size > size - (source.tell() - start):
                    raise ValueError("invalid custom section name")
                row["name"] = source.read(name_size).decode()
            elif kind[0] in {10, 11}:
                row["entries"] = number(source)
            if source.tell() > start + size:
                raise ValueError("section prefix exceeds its payload")
            remaining = start + size - source.tell()
            while remaining:
                chunk = source.read(min(remaining, 65536))
                if not chunk:
                    raise ValueError("truncated section body")
                remaining -= len(chunk)
            rows.append(row)
        decoded = source.tell()
    return {"deliveredBytes": path.stat().st_size, "decodedBytes": decoded, "sections": rows}

site = Path(sys.argv[1]).resolve()
for path in sorted(site.rglob("*")):
    if path.is_file() and (path.suffix == ".wasm" or path.name.endswith(".wasm.gz.bin")):
        print(json.dumps({"path": path.relative_to(site).as_posix(), **inspect(path)}, ensure_ascii=False))
