"""🔎️ Names the first project two seals of the same frozen tree hold differently, then the first differing file.

usage: python3 -I first-difference.py <seal before> <file list before> <seal after> <file list after>
"""
import json
import pathlib
import sys

before, before_files, after, after_files = map(pathlib.Path, sys.argv[1:])
old, new = (json.loads((folder / "query.json").read_bytes())["projects"] for folder in (before, after))
names = lambda rows: {row["name"]: row for row in rows}
left, right = names(old), names(new)
differing = sorted(name for name in left.keys() | right.keys() if left.get(name) != right.get(name))
if differing:
    name = differing[0]
    one, other = left.get(name) or {}, right.get(name) or {}
    print(f"{len(differing)} projects differ, first: {name} in {sorted(key for key in one.keys() | other.keys() if one.get(key) != other.get(key))}")
else:
    print(f"all {len(left)} projects are equal")
rows = lambda path: dict(line.split("\t") for line in path.read_text(encoding="utf-8").splitlines())
held, made = rows(before_files), rows(after_files)
files = sorted(path for path in held.keys() | made.keys() if held.get(path) != made.get(path))
print(f"{len(files)} files differ" + (f", first: {files[0]}" if files else ""))
