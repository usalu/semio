"""🔎️ Find live Rust module paths whose explicit file owner is absent."""
import argparse
import json
import os
import re
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("roots", nargs="+", type=Path)
args = parser.parse_args()
attribute = re.compile(r'#\s*\[\s*path\s*=\s*"([^"\n\\]+)"\s*\]\s*(?:#\s*\[[^\n]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;')
skip = {"target", "node_modules", ".git", ".cache", "dist"}
for root in args.roots:
    count = 0
    missing = []
    for directory, folders, entries in os.walk(root):
        folders[:] = [name for name in folders if name not in skip]
        for entry in entries:
            if not entry.endswith(".rs"):
                continue
            path = Path(directory) / entry
            source = path.read_text(encoding="utf-8")
            for match in attribute.finditer(source):
                count += 1
                requested, name = match.groups()
                owner = path.parent / requested
                if owner.is_file():
                    continue
                missing.append({
                    "file": str(path),
                    "line": source.count("\n", 0, match.start()) + 1,
                    "module": name,
                    "owner": str(owner),
                })
    print(json.dumps({"root": str(root), "explicitPaths": count, "missing": missing}, ensure_ascii=False))
