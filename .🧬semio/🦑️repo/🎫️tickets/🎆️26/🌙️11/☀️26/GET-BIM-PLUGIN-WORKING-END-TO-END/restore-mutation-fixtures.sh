#!/usr/bin/env bash
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
base='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures'
{ git -c core.quotepath=off diff HEAD --name-only -- "$base/🧬️mutations"
  for n in 🌀️arc-window 🚪️straight-openings 🧩️room-joins; do echo "$base/💡️inferences/🧊️element-solids/$n/🔣️.json"; done; } | python3 -I -c '
import sys, json, subprocess
def norm(v):
    if isinstance(v, dict): return {k: norm(x) for k, x in v.items()}
    if isinstance(v, list): return [norm(x) for x in v]
    if isinstance(v, (int, float)) and not isinstance(v, bool): return float(v)
    return v
restored, skipped, same = 0, [], 0
for path in sys.stdin.read().split("\n"):
    if not path: continue
    head = subprocess.run(["git", "show", "HEAD:" + path], capture_output=True).stdout
    work = open(path, "rb").read()
    if head == work: same += 1; continue
    if norm(json.loads(head)) != norm(json.loads(work)): skipped.append(path); continue
    open(path, "wb").write(head); restored += 1
print("restored", restored, "unchanged", same, "skipped", len(skipped))
for p in skipped: print("SKIP", p)
'
