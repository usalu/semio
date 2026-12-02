#!/usr/bin/env bash
# 🔁 Run every 3D row not yet recorded in <dir>/*/results.jsonl, one pass per boot-hang, so an aborting row never hides the rows after it. Usage: rerun-3d-rest.sh <dir>
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; M="$T/🗑️generated/matrix-v3"
cd "$T/matrix-v3"
for n in $(seq 1 30); do
  DONE=$(cat "$1"/*/results.jsonl 2>/dev/null | PYTHONIOENCODING=utf-8 python -c "import json,sys;print(' '.join(json.loads(l)['id'].removeprefix('3d.').removeprefix('reload ') for l in sys.stdin if l.strip()))")
  IDS=$(node run.mjs 3d --list | grep "$(printf '	')" | cut -f1 | while read i; do case " $DONE " in *" $i "*) ;; *) printf '%s,' "$i";; esac; done)
  [ -z "$IDS" ] && break
  echo "3d rest pass $n start $(date +%H:%M)" >> "$M/all.log"
  node run.mjs 3d --only "${IDS%,}" --out "$1/p$n" > "$1/p$n.out" 2>&1; echo "3d rest pass $n rc=$? $(date +%H:%M)" >> "$M/all.log"
  grep -q '^BOOT-HANG' "$1/p$n.out" && ! grep -q '"id":"3d\.' "$1/p$n/results.jsonl" 2>/dev/null && break
done
