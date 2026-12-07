import os, sys
Q = "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H403/queue.txt"
mode = sys.argv[1]
lines = open(Q, encoding="utf8").read().split("\n")
import json
mine = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "queue.json"), encoding="utf8"))
lines = [line for line in lines if line.split(" ")[0] not in {row[0] for row in mine}]
have = {line.split(" ")[0] for line in lines}
front = [" ".join(row) for row in mine if not any(a not in have and a not in [r[0] for r in mine] for a in (row[2].split(",") if len(row) > 2 else []))]
at = len(lines) if lines[-1] else len(lines) - 1
lines = lines[:at] + front + lines[at:]
target = sys.argv[2] if mode == "dry" else Q
tmp = target + ".rc1tmp"
open(tmp, "w", encoding="utf8").write("\n".join(lines))
os.replace(tmp, target)
print("wrote", target, len(lines))
