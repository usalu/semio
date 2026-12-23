"""🧾️ Prints each compile error of a check log once, without warnings: rust-errors.py <log> [lines-per-error]"""
import re
import sys

text = open(sys.argv[1], errors="replace").read()
height = int(sys.argv[2]) if len(sys.argv) > 2 else 12
seen = set()
for block in re.split(r"\n(?=error|warning|\s+Checking|\s+Compiling|\[units\])", text):
    if not block.startswith("error") or "could not compile" in block[:40]:
        continue
    lines = [line[:230] for line in block.split("\n")[:height]]
    key = "\n".join(lines[:2])
    if key not in seen:
        seen.add(key)
        print("\n".join(lines), end="\n~~\n")
print(len(seen), "different errors")
