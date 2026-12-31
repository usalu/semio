# 🔗️ Plans of one component with the setting live gives its own graph processes, one at a time through the hub's gate, from 23:30 on: (1) a first plan of the graph pair on a fresh copy of this machine's unmarked store, then two pairs of live and the pair on the store it marked; (2) live beside a second first plan on another fresh copy; (3) the switch rounds of live. usage, from the checkout root: real-setting-chain.sh <output file>
D=$(cd "$(dirname "$0")" && pwd); R=$PWD; O=$1; B=$(ls ~/Library/Caches/semio/runtimes/bun/90987a3a*/bun); G="$D/../FAST-LANDINGS-AND-TESTS/hub-calm.py"
I="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs"; P=~/.local/share/semio; C="$R/.cache/f/closure-graph-check"
SET=($("$B" "$D/live-setting.ts")); [ ${#SET[@]} -ge 2 ] || { echo "live's setting is not readable"; exit 1; }
clean() { [ -d "$C" ] && rm -r "$C"; return 0; }
trap clean EXIT
fresh() { clean; cp -R "$R/.cache/f/closure-graph" "$C"; }
until [ "$(date +%H%M)" -ge 2330 ] || [ "$(date +%H%M)" -lt 630 ]; do sleep 20; done
: > "$O"
one() { python3 -I "$G" wait || exit 1; echo "== $1 $(date +%T) load $(sysctl -n vm.loadavg)" >> "$O"; shift; python3 -I "$G" run env BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 "${SET[@]}" "$@" 2>&1 | grep -vE '^t=' | grep -E '^setting|whole |command-sources|second walk|list from|maximum resident|peak memory|rror|ENOENT' | cut -c1-200 >> "$O"; }
live() { one "$1" /usr/bin/time -l "$B" "$D/import-phase.ts" live; }
pair() { one "$1" GRAPH="$R/$I/🌳️closure-graph/🟨️.mjs" TURN="$P/a-stored-import-list-is-believed-when-it-was-checked-stage/tree/$I/🌳️closure-graph/🪧️first-build/" /usr/bin/time -l "$B" "$D/import-phase.ts" "$P/a-checked-walk-is-not-walked-again-stage/tree/$I/🟨️.mjs"; }
fresh; pair "first plan 1, graph pair"; live "pair 1, live"; pair "pair 1, graph pair"; pair "pair 2, graph pair"; live "pair 2, live"
fresh; live "beside first plan 2, live"; pair "first plan 2, graph pair"; clean
echo "plans done" >> "$O"
bash "$D/runtime-switch-rounds.sh" "$D/🗑️generated/runtime-switch-rounds.txt"
