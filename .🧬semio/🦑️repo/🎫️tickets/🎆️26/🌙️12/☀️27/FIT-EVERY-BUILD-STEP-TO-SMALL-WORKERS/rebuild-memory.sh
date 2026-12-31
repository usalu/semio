# 🧠️ Peak memory, time and CPU of the import phase of one component from an empty and from a filled graph store, with live's text and with the stage's, one after another; own graph folder `.cache/f/closure-graph-check`, removed after each pair. Waits first for the end of true-stamps-check.sh. usage, from the checkout root: rebuild-memory.sh <output file>
D=$(cd "$(dirname "$0")" && pwd); R=$PWD; B=$(ls ~/Library/Caches/semio/runtimes/bun/90987a3a*/bun); I="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs"; S=~/.local/share/semio/a-stamp-belongs-to-the-text-it-was-read-from-stage/tree
for i in $(seq 1 400); do tail -1 "$D/🗑️generated/true-stamps.txt" | grep -qx done && break; sleep 10; done
tail -1 "$D/🗑️generated/true-stamps.txt" | grep -qx done || { echo "comparison did not end"; exit 1; }
: > "$1"; [ -d "$R/.cache/f/closure-graph-check" ] && rm -r "$R/.cache/f/closure-graph-check"
for who in stage live; do
  [ $who = stage ] && base="$S/$I" || base="$R/$I"
  for w in empty filled; do
    echo "== $who $w $(date +%T) load $(sysctl -n vm.loadavg)" >> "$1"
    BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 GRAPH="$base/🌳️closure-graph/🟨️.mjs" /usr/bin/time -l "$B" "$D/import-phase.ts" "$base/🟨️.mjs" 2>&1 | grep -vE '^t=' | grep -E 'whole |command-sources|second walk|saved|maximum resident|peak memory|rror' | cut -c1-200 >> "$1"
  done
  [ -d "$R/.cache/f/closure-graph-check" ] && rm -r "$R/.cache/f/closure-graph-check"
done
cat "$1"
