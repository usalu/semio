#!/usr/bin/python3 -I
"""🩹️ Writes one patch per restore from the resolved (else merged) files of a work folder: patches.py <work> <out> <headers.json>."""
import difflib, json, os, sys

work, out, headers = sys.argv[1:4]
for name, spec in json.load(open(headers, encoding="utf-8")).items():
    parts = [spec["header"].rstrip("\n") + "\n"]
    for label in spec["files"]:
        folder = f"{work}/{label}"
        path = open(f"{folder}/path", encoding="utf-8").read()
        before = open(f"{folder}/ours", encoding="utf-8").read().splitlines(True)
        result = f"{folder}/resolved" if os.path.exists(f"{folder}/resolved") else f"{folder}/merged"
        after = open(result, encoding="utf-8").read().splitlines(True)
        parts.extend(difflib.unified_diff(before, after, f"a/{path}", f"b/{path}"))
    open(f"{out}/{name}.patch", "w", encoding="utf-8").write("".join(line if line.endswith("\n") else line + "\n\\ No newline at end of file\n" for line in parts))
    print(name, len(parts))
