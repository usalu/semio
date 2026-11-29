#!/bin/zsh
# usage (cwd = checkout): typecheck-guarded.sh <jsonl> <stage-dir>...   typecheck window under the budget-table mutex (Addendum 21:00): saves the table, runs typecheck-window.sh, verifies the table is byte-identical, releases
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; M="$T/wave-1127/proof-slots/budget-table"
B="🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json"; keep="$T/wave-1127/🗑️generated/H192/budget-table.saved"
until mkdir "$M" 2>/dev/null; do
  since=$(sed -n 2p "$M/owner" 2>/dev/null); [ -n "$since" ] && [ $(( $(date +%s)-since )) -gt 1200 ] && echo "stale mutex of $(sed -n 1p $M/owner): restore from its copy first" >&2
  sleep 60
done
{ echo H192; date +%s; } > "$M/owner"; cp "$B" "$keep"
"$T/🧰️scripts/H192/typecheck-window.sh" "$@"; code=$?
if ! cmp -s "$B" "$keep"; then cp "$keep" "$B"; echo "table restored from copy" >&2; fi
python3 -c "import json,sys;p=[r['path'] for r in json.load(open(sys.argv[1],encoding='utf8'))['files']];sys.exit(0 if p==sorted(p) and len(set(p))==len(p) else 1)" "$B" && cmp -s "$B" "$keep" && echo "table byte-identical and valid" || echo "TABLE CHECK FAILED" >&2
rm -r "$M"; exit $code
