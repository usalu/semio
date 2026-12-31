"""🔁 sub.py <file> <edits.json>: exact replacements [[old, new], …], each old must occur exactly once."""
import json, sys
path, edits = sys.argv[1], json.load(open(sys.argv[2]))
text = open(path).read()
for old, new in edits:
    n = text.count(old)
    if n != 1: sys.exit(f"{n} x {old[:90]}")
    text = text.replace(old, new)
open(path, "w").write(text)
