# 🔁️ Two pairs in turns of live and the checked walk, the first pair with live first, the second with the stage first, each in a new process; the stage's store is a copy of this machine's store that a run before has marked. Waits for marked-store-check.sh. usage, from the checkout root: checked-walk-pairs.sh <output file>
D=$(cd "$(dirname "$0")" && pwd); R=$PWD; O=$1; B=$(ls ~/Library/Caches/semio/runtimes/bun/90987a3a*/bun); I="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs"; S=~/.local/share/semio/a-checked-walk-is-not-walked-again-stage/tree
for i in $(seq 1 700); do tail -1 "$D/🗑️generated/marked-store.txt" 2>/dev/null | grep -qx done && break; sleep 10; done
tail -1 "$D/🗑️generated/marked-store.txt" | grep -qx done || { echo "the run before did not end"; exit 1; }
: > "$O"; [ -d "$R/.cache/f/closure-graph-check" ] && rm -r "$R/.cache/f/closure-graph-check"; cp -R "$R/.cache/f/closure-graph" "$R/.cache/f/closure-graph-check"
G="$D/../FAST-LANDINGS-AND-TESTS/hub-calm.py"
one() { python3 -I "$G" wait || exit 1; echo "== $1 $(date +%T) load $(sysctl -n vm.loadavg)" >> "$O"; shift; python3 -I "$G" run env BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 /usr/bin/time -l "$@" 2>&1 | grep -vE '^t=' | grep -E 'whole |command-sources|second walk|list from|maximum resident|peak memory|rror|ENOENT' | cut -c1-200 >> "$O"; }
stage() { one "$1" env GRAPH="$R/$I/🌳️closure-graph/🟨️.mjs" TURN="$HOME/.local/share/semio/a-stored-import-list-is-believed-when-it-was-checked-stage/tree/$I/🌳️closure-graph/🪧️first-build/" "$B" "$D/import-phase.ts" "$S/$I/🟨️.mjs"; }
stage "marks the copy, not counted"; one "pair 1 live" "$B" "$D/import-phase.ts" live; stage "pair 1 stage"; stage "pair 2 stage"; one "pair 2 live" "$B" "$D/import-phase.ts" live
rm -r "$R/.cache/f/closure-graph-check"; echo done >> "$O"; cat "$O"
