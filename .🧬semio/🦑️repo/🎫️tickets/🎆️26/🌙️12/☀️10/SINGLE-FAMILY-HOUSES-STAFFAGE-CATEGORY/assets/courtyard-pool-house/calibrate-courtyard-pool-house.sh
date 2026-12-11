#!/bin/sh
# 📐 Measures the outer area of every thermal region of the probe document at the four scales and prints the mean per region.
cd "$(dirname "$0")"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
FILE="${1:-🗑️generated/courtyard-pool-house-probe/🔣️.json}"
for s in 500 200 100 50; do $BUN measure-courtyard-pool-house.ts "$FILE" $s thermal-coverage AreaM2 > 🗑️generated/th$s.jsonl 2> 🗑️generated/th$s.err; done
python3 - <<'P'
import json
rows = {}
for s in (500, 200, 100, 50):
    for line in open(f"🗑️generated/th{s}.jsonl"):
        m = json.loads(line)
        k = m["name"].split(":")
        if k[0] == "info" and k[1] in ("outerAreaM2", "exposedAreaM2") and len(k) == 3:
            rows.setdefault(k[2], {}).setdefault(k[1][:3], {})[s] = round(m["value"], 1)
for region, v in rows.items():
    fine = (v["out"][50] + v["out"][100]) / 2
    print(f'"{region}": {round(fine, 1)},  # outer {v["out"]} exposed {v["exp"]} fine spread {abs(v["out"][50] - v["out"][100]) / fine:.2f} coarse {max(abs(v["out"][s] - fine) / fine for s in (200, 500)):.2f}')
P
