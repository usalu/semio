#!/usr/bin/env python3
"""🔎️ Per file: string literals, items and match arms we added to final-src or gateway-src that the same file of live-next does not have, though others' names elsewhere may hide them.

Usage: per-file.py [--scope 🧰️framework]
"""
import argparse
import filecmp
import os
import pathlib
import re

TREES = pathlib.Path(__file__).resolve().parents[8] / ".cache/native-mcp"
STRING = re.compile(r'"((?:[^"\\\n]|\\.){2,200})"')
ITEM = re.compile(r"\b(?:fn|struct|enum|trait|const|static)\s+([A-Za-z_]\w{2,})")
parser = argparse.ArgumentParser()
parser.add_argument("--scope", default="🧰️framework")
arguments = parser.parse_args()


def parts(path):
    text = path.read_text(errors="replace") if path.exists() else ""
    return set(STRING.findall(text)), set(ITEM.findall(text))


result = {}
for tree in ("final-src", "gateway-src"):
    root = TREES / tree
    for base, folders, names in os.walk(root / arguments.scope):
        folders[:] = [folder for folder in folders if folder not in ("target", "node_modules", "🤖️generated", ".git")]
        for name in names:
            if not name.endswith((".rs", ".wit", ".ts", ".json")):
                continue
            ours = pathlib.Path(base, name)
            relative = ours.relative_to(root)
            origin, merged = TREES / "src" / relative, TREES / "live-next" / relative
            if ours.stat().st_size > 2_000_000 or (origin.exists() and filecmp.cmp(ours, origin, shallow=False)):
                continue
            if merged.exists() and filecmp.cmp(ours, merged, shallow=False):
                continue
            (strings, items), (old_strings, old_items), (new_strings, new_items) = parts(ours), parts(origin), parts(merged)
            lost = sorted('"%s"' % value for value in strings - old_strings - new_strings) + sorted(items - old_items - new_items)
            if lost:
                result.setdefault((str(relative), merged.exists()), set()).update(lost)
for (name, exists), lost in sorted(result.items(), key=lambda row: -len(row[1])):
    print(len(lost), "" if exists else "[NO FILE]", name.split("modules/")[-1], " ".join(sorted(lost)[:14])[:420])
