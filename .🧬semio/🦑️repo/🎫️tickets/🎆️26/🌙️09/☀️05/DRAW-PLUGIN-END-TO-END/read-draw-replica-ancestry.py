"""🔍 Read checksum-verified replica file ancestry without loading every path."""

from hashlib import sha256
from pathlib import Path
import json
import mmap
import ast
import struct
import sys


def identity(path):
    stat = path.stat()
    return stat.st_dev, stat.st_ino, stat.st_size, stat.st_mtime_ns


def checkpoint_rows(checkpoint, names, oracle):
    scoped = {name.encode(): name for name in names}
    rows = {}
    with checkpoint.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
        if data[:8] != oracle["MAGIC"] or sha256(data[:72]).digest()[:8] != data[72:80] or any(data[80:96]):
            raise ValueError("Replica checkpoint header checksum")
        version, generation, paths, files, queue, part_count = struct.unpack_from("<6I", data, 8)
        size = struct.unpack_from("<Q", data, 32)[0]
        if version != 1 or size != len(data) - 96 or part_count > 1000:
            raise ValueError("Replica checkpoint length")
        with memoryview(data)[96:] as payload:
            if sha256(payload).digest() != data[40:72]:
                raise ValueError("Replica checkpoint payload checksum")
        starts = {}
        offset = 96 + part_count * 32
        for index in range(part_count):
            entry = 96 + index * 32
            name = data[entry:entry + 24].split(b"\0", 1)[0].decode("ascii")
            length = struct.unpack_from("<Q", data, entry + 24)[0]
            starts[name] = offset, length
            offset += length
        if offset != len(data) or len(starts) != part_count:
            raise ValueError("Replica checkpoint part directory")

        def at(part, format, index):
            offset, length = starts[part]
            width = struct.calcsize(format)
            if (index + 1) * width > length:
                raise ValueError(f"Replica checkpoint column {part}")
            return struct.unpack_from(format, data, offset + index * width)[0]

        origin_offset, origin_size = starts["origins"]
        origins = data[origin_offset:origin_offset + origin_size].decode().split("\n")
        page_offset, page_size = starts["book.pages"]
        path_ids = {}
        for identifier in range(paths):
            length = at("book.lengths", "<H", identifier)
            start = int(at("book.starts", "<d", identifier))
            if start < 0 or start + length > page_size:
                raise ValueError("Replica path book bounds")
            raw = data[page_offset + start:page_offset + start + length]
            if raw in scoped:
                if oracle["fnv"](raw) != at("book.hashes", "<I", identifier):
                    raise ValueError("Scoped replica path hash")
                path_ids[identifier] = scoped[raw]

        def entry(family, row, flag):
            start, length = starts[family + ".sha"]
            digest = data[start + row * 32:start + (row + 1) * 32]
            return oracle["entry_of"](
                flag, at(family + ".ms", "<d", row), at(family + ".counter", "<I", row),
                at(family + ".origin", "<H", row), at(family + ".bytes", "<d", row),
                digest, 0, 0, None, origins, False)

        for identifier, name in path_ids.items():
            if identifier >= starts["files.flags"][1]:
                continue
            flag = at("files.flags", "<B", identifier)
            if flag & 1:
                rows.setdefault(name, {})["files"] = entry("files", identifier, flag)
        for row in range(queue):
            identifier = at("queue.ids", "<i", row)
            if identifier in path_ids:
                name = path_ids[identifier]
                rows.setdefault(name, {})["queue"] = entry("queue", row, at("queue.flags", "<B", row))
    return generation, rows


report, checkpoint, log, oracle_path, output = map(Path, sys.argv[1:])
cut = json.loads(report.read_text())
paths = {row["path"] for row in cut["items"] + cut["heldScope"]["items"]}
original = identity(checkpoint), identity(log)
module = ast.parse(oracle_path.read_text(), filename=str(oracle_path))
last = module.body.pop()
if not isinstance(last, ast.Expr) or ast.unparse(last) != "main()":
    raise ValueError("Unexpected replica oracle entry point")
oracle = {"__file__": str(oracle_path)}
exec(compile(module, str(oracle_path), "exec"), oracle)
generation, rows = checkpoint_rows(checkpoint, paths, oracle)
wal = oracle["scan_wal"](log.read_bytes())
if wal["verdict"] not in {"clean", "empty"} or wal["generation"] not in {generation, None}:
    raise ValueError("Replica WAL cannot be combined with checkpoint")
for record in wal["records"]:
    path = record.get("path")
    if path in paths:
        rows.setdefault(path, {})[record["kind"]] = record["entry"]
if original != (identity(checkpoint), identity(log)):
    raise ValueError("Replica state changed during read")
with output.open("x", encoding="utf-8") as file:
    json.dump({"generation": generation, "walRecords": len(wal["records"]), "rows": rows}, file, ensure_ascii=False, indent=2)
print(json.dumps({"generation": generation, "paths": len(paths), "rows": len(rows), "walRecords": len(wal["records"])}))
