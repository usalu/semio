"""🔁️ sub.py <file> <pairs.txt>: exact replacements in a generator; pairs are blocks `<<<\nold\n===\nnew\n>>>`; every old text must occur exactly once, else nothing is written."""
import sys, re
path, pairs = sys.argv[1], open(sys.argv[2], encoding="utf8").read()
text = open(path, encoding="utf8").read()
for old, new in re.findall(r"<<<\n(.*?)\n===\n(.*?)\n>>>", pairs, re.S):
    if text.count(old) != 1:
        sys.exit(f"{text.count(old)} times: {old[:90]}")
    text = text.replace(old, new)
open(path, "w", encoding="utf8").write(text)
print("replaced")
