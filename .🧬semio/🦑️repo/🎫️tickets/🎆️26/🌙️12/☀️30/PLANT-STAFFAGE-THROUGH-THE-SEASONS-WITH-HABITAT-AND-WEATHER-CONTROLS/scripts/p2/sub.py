"""🔁️ sub.py <file> <edits.json>: exact one-time replacements in a generator ([[old, new], …]); refuses an old text that is absent or not unique."""
import json, sys
path, edits = sys.argv[1], json.load(open(sys.argv[2]))
text = open(path).read()
for old, new in edits:
    n = text.count(old)
    if n != 1: sys.exit(f"{n} matches for: {old[:90]}")
    text = text.replace(old, new)
open(path, "w").write(text)
print("ok", len(edits))
