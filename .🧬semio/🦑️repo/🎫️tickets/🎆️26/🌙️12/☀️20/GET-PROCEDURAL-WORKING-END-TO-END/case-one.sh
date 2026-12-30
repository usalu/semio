#!/bin/bash
# 1️⃣ Exactly one slider case behind the gate: case-one.sh <site> <2d|3d> <kind> <name> <run number>
cd "$(dirname "$0")" || exit 1
./gate.sh || exit 3
FIRST_RUN=$5 ./fallback-cases.sh "$1" "$2" "$3" 1 "🗑️generated/graft/$4.jsonl" | python3 -I -c '
import json,sys
for l in sys.stdin:
    r=json.loads(l); s=r.get("shape") or {}
    print("run",r["run"],"ok",r.get("ok"),"drawn",r.get("drawn"),"value",r.get("value"),"shape",(s.get("width"),s.get("height")),"vector",r.get("vector"),"busy",r.get("busy"),"notices",r.get("notices"),"faults",r.get("faults"),r.get("error") or "",{k:r[k] for k in ("fittedScale","wheelScale","afterScale","wheeledWidth","fittedWidth") if r.get(k) is not None})'
