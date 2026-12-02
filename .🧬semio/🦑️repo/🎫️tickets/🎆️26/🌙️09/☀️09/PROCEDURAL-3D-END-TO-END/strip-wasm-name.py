"""🧹 Remove only the WebAssembly name section while recording exact input and output hashes."""
import hashlib
import json
from pathlib import Path
import sys

source, target = map(Path, sys.argv[1:])

def leb(stream):
    value = shift = 0
    while True:
        byte = stream.read(1)
        if not byte:
            raise ValueError("truncated LEB128")
        number = byte[0]
        value |= (number & 127) << shift
        if number < 128:
            return value
        shift += 7
        if shift > 35:
            raise ValueError("invalid section length")

def digest(path):
    result = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            result.update(chunk)
    return result.hexdigest()

target.parent.mkdir(parents=True, exist_ok=True)
removed = []
with source.open("rb") as original, target.open("wb") as output:
    header = original.read(8)
    if header != b"\0asm\1\0\0\0":
        raise ValueError("expected WebAssembly version 1")
    output.write(header)
    while original.tell() < source.stat().st_size:
        section_start = original.tell()
        section_id = original.read(1)[0]
        size = leb(original)
        payload_start = original.tell()
        end = payload_start + size
        if end > source.stat().st_size:
            raise ValueError("section extends beyond input")
        name = ""
        if section_id == 0:
            name_length = leb(original)
            name = original.read(name_length).decode("utf-8")
        if name == "name":
            removed.append({"offset": section_start, "bytes": end - section_start})
            original.seek(end)
            continue
        original.seek(section_start)
        remaining = end - section_start
        while remaining:
            chunk = original.read(min(remaining, 1024 * 1024))
            if not chunk:
                raise ValueError("truncated section")
            output.write(chunk)
            remaining -= len(chunk)
if len(removed) != 1:
    target.unlink()
    raise ValueError("expected exactly one name section")
print(json.dumps({"input": str(source), "inputSha256": digest(source), "output": str(target), "outputSha256": digest(target), "removed": removed}))
