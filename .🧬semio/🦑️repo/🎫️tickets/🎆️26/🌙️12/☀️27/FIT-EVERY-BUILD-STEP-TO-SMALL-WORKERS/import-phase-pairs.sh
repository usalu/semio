# ⏱️ Runs import-phase.ts in turns with live's text and a stage's text, three times each. usage, from the checkout root: import-phase-pairs.sh <path of the stage's script-inputs> <output file>
B=$(ls ~/Library/Caches/semio/runtimes/bun/90987a3a*/bun); D=$(dirname "$0"); : > "$2"
for n in 1 2 3; do for w in live "$1"; do echo "== run $n $([ "$w" = live ] && echo live || echo stage) $(date +%T) load $(sysctl -n vm.loadavg)" >> "$2"; BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 timeout -k 5 600 "$B" "$D/import-phase.ts" "$w" 2>&1 | grep -vE '^t=|^\s*$' | cut -c1-600 >> "$2"; done; done; echo done >> "$2"
