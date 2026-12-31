# 🧷️ The import repair on true stamps on the real tree: own graph folder filled once, then stage and live in turns; the results must be equal. usage, from the checkout root: true-stamps-check.sh <output file>
B=$(ls ~/Library/Caches/semio/runtimes/bun/90987a3a*/bun); D=$(dirname "$0"); H=~/.local/share/semio; I="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs"
one() { echo "== $1 $(date +%T) load $(sysctl -n vm.loadavg)"; shift; env BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 "$@" 2>&1 | grep -vE '^t=|^\s*$' | cut -c1-400; }
stage() { one "$1" GRAPH="$H/a-stamp-belongs-to-the-text-it-was-read-from-stage/tree/$I/🌳️closure-graph/🟨️.mjs" timeout -k 5 1500 "$B" "$D/import-phase.ts" "$H/a-stored-walk-on-true-stamps-stage/tree/$I/🟨️.mjs"; }
live() { one "$1" timeout -k 5 900 "$B" "$D/import-phase.ts" live; }
{ stage "stage fills its graph"; stage "stage 1"; live "live 1"; stage "stage 2"; live "live 2"; echo done; } > "$1"
