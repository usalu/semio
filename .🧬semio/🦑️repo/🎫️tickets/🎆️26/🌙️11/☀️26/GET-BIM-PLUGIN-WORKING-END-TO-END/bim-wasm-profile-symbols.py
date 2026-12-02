import argparse
import json
import mmap
import os
import re
import sys
from collections import defaultdict
from pathlib import Path


def leb(data, position):
    value = 0
    for shift in range(0, 70, 7):
        byte = data[position]
        position += 1
        value |= (byte & 127) << shift
        if byte < 128:
            return value, position
    raise ValueError("Invalid LEB")


def string(data, position):
    size, start = leb(data, position)
    return bytes(data[start:start + size]).decode("utf-8", "replace"), start + size


def subsections(data, start, end):
    while start < end:
        kind = data[start]
        size, content = leb(data, start + 1)
        yield kind, content, content + size
        start = content + size


def imports(data, start):
    total, position = leb(data, start)
    functions = 0
    for _ in range(total):
        _, position = string(data, position)
        _, position = string(data, position)
        kind = data[position]
        position += 1
        if kind == 0:
            functions += 1
            _, position = leb(data, position)
        elif kind in (1, 2):
            position += int(kind == 1)
            flags, position = leb(data, position)
            _, position = leb(data, position)
            if flags & 1:
                _, position = leb(data, position)
        elif kind == 3:
            position += 2
        elif kind == 4:
            position += 1
            _, position = leb(data, position)
        else:
            raise ValueError(f"Unknown import {kind}")
    return functions


def symbols(data, start, end):
    version, start = leb(data, start)
    if version != 2:
        return {}
    for kind, start, _ in subsections(data, start, end):
        if kind != 8:
            continue
        count, position = leb(data, start)
        functions = {}
        for _ in range(count):
            kind = data[position]
            flags, position = leb(data, position + 1)
            defined = not flags & 0x10
            if kind in (0, 2, 4, 5):
                index, position = leb(data, position)
                if defined or flags & 0x40:
                    name, position = string(data, position)
                    if kind == 0 and defined:
                        functions[index] = name
            elif kind == 1:
                _, position = string(data, position)
                if defined:
                    for _ in range(3):
                        _, position = leb(data, position)
            elif kind == 3:
                _, position = leb(data, position)
            else:
                raise ValueError(f"Unknown symbol {kind}")
        return functions
    return {}


def wasm(data, start, end):
    function_base = 0
    code = None
    names = {}
    for kind, begin, finish in subsections(data, start + 8, end):
        if kind == 2:
            function_base = imports(data, begin)
        elif kind == 10:
            code = begin
        elif kind == 0:
            name, content = string(data, begin)
            if name == "linking":
                names = symbols(data, content, finish)
    if code is None:
        return
    count, position = leb(data, code)
    for index in range(function_base, function_base + count):
        size, position = leb(data, position)
        yield index, position, size, names.get(index)
        position += size


padded = re.compile(b"[\\x80-\\xff]{4}[\\x00-\\x0f\\x70-\\x7f]")


def normalized(data, position, size):
    body = data[position:position + size]
    return padded.sub(lambda match: bytes((128, 128, 128, 128, 0)), body)


def archive_members(data):
    if data[:8] != b"!<arch>\n":
        return
    position = 8
    while position + 60 <= len(data):
        header = data[position:position + 60]
        size = int(header[48:58].strip())
        start = position + 60
        end = start + size
        if header.startswith(b"#1/"):
            start += int(header[3:16].strip())
        if data[start:start + 8] == b"\0asm\1\0\0\0":
            yield start, end
        position = end + size % 2


parser = argparse.ArgumentParser()
parser.add_argument("core", type=Path)
parser.add_argument("stack_summary", type=Path)
parser.add_argument("cargo_log", type=Path)
parser.add_argument("package_pattern")
parser.add_argument("--near", action="store_true")
args = parser.parse_args()
profiles = json.loads(args.stack_summary.read_text())
frames = {
    int(re.search(r"\[(\d+)\]", frame["functionName"])[1])
    for stack in profiles[0]["stacks"]
    for frame in stack["stack"]
    if frame["functionName"].startswith("wasm-function[")
}
needles = defaultdict(dict)
with args.core.open("rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as data:
    for index, start, size, _ in wasm(data, 0, len(data)):
        if index in frames:
            needles[size][normalized(data, start, size)] = index

pattern = re.compile(args.package_pattern)
archives = {}
with args.cargo_log.open() as file:
    for line in file:
        if not line.startswith('{"reason":"compiler-artifact"'):
            continue
        artifact = json.loads(line)
        name = artifact["target"]["name"]
        if pattern.search(name):
            archives.update((Path(file), name) for file in artifact["filenames"] if file.endswith(".rlib") and os.path.isfile(file))

matches = defaultdict(set)
near = defaultdict(dict)
for path, package in archives.items():
    with path.open("rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as data:
        for start, end in archive_members(data):
            for index, position, size, name in wasm(data, start, end):
                if not name or size not in needles:
                    continue
                body = normalized(data, position, size)
                linked = needles[size].get(body)
                if linked is not None:
                    matches[linked].add((package, name))
                if linked is None and args.near and size >= 50:
                    for target, index in needles[size].items():
                        same = sum(a == b for a, b in zip(body, target, strict=True))
                        if same >= size * 0.85:
                            near[index][package, name] = (same, size)
print(json.dumps({
    "archives": len(archives),
    "frames": len(frames),
    "matches": {index: sorted(names) for index, names in matches.items()},
    "near": {index: sorted(((same, size, package, name) for (package, name), (same, size) in names.items()), reverse=True)[:5] for index, names in near.items() if not matches[index]},
}, indent=2))
