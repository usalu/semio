import re
import sys
import tomllib
from pathlib import Path


def graph(path):
    rows = tomllib.loads(path.read_text(encoding="utf-8"))["package"]
    def identity(row):
        return (row["name"], row["version"], row.get("source", ""), row.get("checksum", ""))
    def target(text):
        name, version, source = re.fullmatch(r"(\S+)(?: (\S+))?(?: \((.*)\))?", text).groups()
        matches = [row for row in rows if row["name"] == name
                   and version in (None, row["version"])
                   and source in (None, row.get("source"))]
        if len(matches) != 1:
            raise ValueError(f"{path}: ambiguous dependency {text}")
        return identity(matches[0])
    return {identity(row): {target(dep) for dep in row.get("dependencies", [])} for row in rows}


seed, cargo = map(graph, map(Path, sys.argv[1:]))
for row, dependencies in cargo.items():
    if row not in seed:
        print("new package", row)
    for dependency in sorted(dependencies - seed.get(row, set())):
        print("new edge", row, "->", dependency)
