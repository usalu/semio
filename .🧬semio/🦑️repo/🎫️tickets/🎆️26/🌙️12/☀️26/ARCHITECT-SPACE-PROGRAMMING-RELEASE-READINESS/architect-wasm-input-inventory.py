"""📦️ Counts observed WebAssembly object payloads in the Cargo archives named by one managed run."""
import json
import sys
from collections import defaultdict
from pathlib import Path


def section_length(data):
    value = 0
    for shift in range(0, 35, 7):
        raw = data.read(1)
        if not raw:
            raise ValueError("truncated section length")
        part = raw[0]
        value |= (part & 127) << shift
        if not part & 128:
            return value
    raise ValueError("oversized section length")


def object_code(data, end):
    if data.read(8) != b"\x00asm\x01\x00\x00\x00":
        return False, 0
    code = 0
    while data.tell() < end:
        section = data.read(1)
        size = section_length(data)
        following = data.tell() + size
        if following > end:
            raise ValueError("section exceeds archive object")
        if section == b"\x0a":
            code += size
        data.seek(following)
    return True, code


def archive_code(path):
    objects = code = 0
    with path.open("rb") as data:
        if data.read(8) != b"!<arch>\n":
            return objects, code
        while header := data.read(60):
            if len(header) != 60 or header[58:60] != b"`\n":
                raise ValueError("invalid archive header")
            name = header[:16].rstrip()
            size = int(header[48:58].rstrip())
            end = data.tell() + size
            if name.startswith(b"#1/"):
                data.seek(int(name[3:]), 1)
            if data.tell() + 8 <= end:
                wasm, length = object_code(data, end)
                objects += wasm
                code += length
            data.seek(end + (size % 2))
    return objects, code


def group_of(package):
    if "semio-s-artifact-stdio-" in package:
        return "STDIO"
    if "architect" in package:
        return "Architect"
    return "Other Semio" if package.startswith("semio-") else "Third-party"


def inspect(log):
    groups = defaultdict(list)
    filenames = set()
    with log.open(errors="replace") as events:
        for raw in events:
            if '"compiler-artifact"' not in raw or ".rlib" not in raw:
                continue
            try:
                event = json.loads(raw)
            except ValueError:
                continue
            package = event.get("package_id", "").split("#")[-1].split("@")[0]
            for filename in event.get("filenames", []):
                if not filename.endswith(".rlib") or "wasm32" not in filename or filename in filenames:
                    continue
                path = Path(filename)
                if not path.is_file():
                    continue
                filenames.add(filename)
                objects, code = archive_code(path)
                groups[group_of(package)].append((code, path.stat().st_size, objects, package))
    return groups


for group, rows in sorted(inspect(Path(sys.argv[1])).items()):
    print(group, len(rows), "archives", sum(row[2] for row in rows), "objects",
          sum(row[0] for row in rows), "code bytes", sum(row[1] for row in rows), "archive bytes")
    for code, size, objects, package in sorted(rows, reverse=True)[:5]:
        print(" ", code, "code bytes", size, "archive bytes", objects, "objects", package)
