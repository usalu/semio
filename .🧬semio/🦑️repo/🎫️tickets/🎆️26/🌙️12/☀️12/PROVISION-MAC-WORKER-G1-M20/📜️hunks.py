"""🧩 Prints the conflict hunks of staged merges in `🗑️generated/merge/` (diff3 markers: local, base, fleet), each line cut to a width, so a conflict can be resolved by reading only what disagrees."""
import os, sys

generated = os.path.join(sys.argv[1], "🗑️generated", "merge")
width = int(os.environ.get("WIDTH", "220"))
for path in sys.argv[2:]:
    lines = open(os.path.join(generated, path), encoding="utf-8", errors="replace").read().split("\n")
    print(f"=== {path}")
    inside = False
    for number, line in enumerate(lines, 1):
        if line.startswith("<<<<<<< "): inside = True; print(f"--- line {number}")
        if inside: print(line[:width])
        if line.startswith(">>>>>>> "): inside = False
