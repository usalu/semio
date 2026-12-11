#!/usr/bin/env bash
set -euo pipefail
label="${1:?label}"; shift
here="$(cd "$(dirname "$0")" && pwd)"
out="$here/🗑️generated/run-slice"
mkdir -p "$out"
start=$(python3 -c 'import time;print(time.time())')
repo "$@" 2>&1 >"$out/$label.out" | python3 -u -c '
import sys,time
s=float(sys.argv[1])
for l in sys.stdin: print("%7.1f %s"%(time.time()-s,l.rstrip()[:300]))
' "$start" >"$out/$label.timeline" || true
python3 -c 'import sys,time;print("total %.1fs"%(time.time()-float(sys.argv[1])))' "$start" >"$out/$label.total"
