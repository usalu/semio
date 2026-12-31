# 🔬️ Where the compile step after the import phase spends its CPU, with live's text and with the checked walk, as CPU profiles of the whole process; the stage's store is a marked copy of this machine's store. Waits for memory-kinds.py. usage, from the checkout root: compile-step-profile.sh <output folder>
D=$(cd "$(dirname "$0")" && pwd); R=$PWD; O=$1; mkdir -p "$O"; B=$(ls ~/Library/Caches/semio/runtimes/bun/90987a3a*/bun); I="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs"; H=$HOME/.local/share/semio; S="$H/a-checked-walk-is-not-walked-again-stage/tree/$I/🟨️.mjs"
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 TURN="$H/a-stored-import-list-is-believed-when-it-was-checked-stage/tree/$I/🌳️closure-graph/🪧️first-build/"
for i in $(seq 1 400); do ps -Ao command= | grep -qE '^[^ ]*/bun [^ ]*/import-phase[.]ts|memory-kinds[.]py /' || break; sleep 10; done
[ -d "$R/.cache/f/closure-graph-check" ] && rm -r "$R/.cache/f/closure-graph-check"; cp -R "$R/.cache/f/closure-graph" "$R/.cache/f/closure-graph-check"
GRAPH="$R/$I/🌳️closure-graph/🟨️.mjs" "$B" "$D/import-phase.ts" "$S" > "$O/marks.txt" 2>&1
GRAPH="$R/$I/🌳️closure-graph/🟨️.mjs" "$B" --cpu-prof --cpu-prof-dir="$O" --cpu-prof-name=stage.cpuprofile "$D/import-phase.ts" "$S" > "$O/stage.txt" 2>&1
"$B" --cpu-prof --cpu-prof-dir="$O" --cpu-prof-name=live.cpuprofile "$D/import-phase.ts" live > "$O/live.txt" 2>&1
rm -r "$R/.cache/f/closure-graph-check"; grep -hE 'command-sources|whole ' "$O/stage.txt" "$O/live.txt" | cut -c1-160; ls -la "$O"
