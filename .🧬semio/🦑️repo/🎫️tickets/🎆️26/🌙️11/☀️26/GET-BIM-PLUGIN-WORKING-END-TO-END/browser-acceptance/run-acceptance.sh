#!/bin/sh
# 🏁️ The full browser acceptance run of one BIM component on a plan B copy, at normal speed: drawing race, 3D examples, scenarios (gap checks run in English and German), crash recovery, speed (last: the four targets of targets.ts, on a port with its own data folder). One browser at a time; a failing step never stops the run.
# usage from the repository root: sh <this file> <component.wasm> [out directory]   (copy the live shell fixes into ~/.frz/planb first; no BIM_HOLD_CAMERA, no BIM_PACE)
here=$(cd "$(dirname "$0")" && pwd); ticket=$(dirname "$here"); root="${PLANB_SRC:-$HOME/.frz/planb/src}"
wasm=$1; [ -f "$wasm" ] || { echo "usage: sh run-acceptance.sh <component.wasm> [out]" >&2; exit 2; }
out=${2:-"$ticket/🗑️generated/acc/run-$(date +%H%M)"}; mkdir -p "$out"
unset BIM_HOLD_CAMERA BIM_PACE
server= ; browser= ; sock="${TMPDIR:-/tmp}/bim-acceptance.sock"
step() { name=$1; shift; echo "== $name $(date +%H:%M:%S)"; "$@" > "$out/$name.log" 2>&1; code=$?; echo "$name exit=$code" | tee -a "$out/summary.txt"; }
await_line() { i=0; until grep -q "$1" "$2"; do i=$((i+1)); [ $i -gt 360 ] && return 1; grep -q "ended with exit code\|^error:" "$2" && return 1; sleep 5; done; }
serve() { BIM_COMPONENT="$wasm" repo capacity run --memory=1024 -- repo tools exec --light --cwd="$root" bun -- "$ticket/planb/serve.mjs" "$root" "$1" "$2" > "$out/serve-$1.log" 2>&1 & server=$!; await_line "\[planb\] listening" "$out/serve-$1.log"; }
open_session() { repo tools exec --light bun -- "$here/session.ts" "$sock" "$out" "http://127.0.0.1:6320" "${1:-en}" > "$out/session.log" 2>&1 & browser=$!; await_line "^ready " "$out/session.log"; }
close_session() { [ -n "$browser" ] && kill "$browser" 2>/dev/null; wait "$browser" 2>/dev/null; browser= ; }
post() { { printf 'globalThis.dir=%s; globalThis.how=%s; globalThis.where=%s;\n' "'$out'" "'${2:-hover}'" "'${3:-plan}'"; cat "$here/$1"; } | curl -s -m 600 --unix-socket "$sock" --data-binary @- http://x/; }
stop_all() { close_session; [ -n "$server" ] && kill "$server" 2>/dev/null; wait "$server" 2>/dev/null; server= ; }
trap stop_all EXIT INT TERM
export BIM_COMPONENT="$wasm"
step module repo tools exec --light --cwd="$root" bun -- "$ticket/planb/module.mjs"
step inject python3 -I "$ticket/guest-recovery-1223/inject-trap.py" "$root"
serve 6320 development || { echo "server 6320 did not start" | tee -a "$out/summary.txt"; exit 1; }
open_session
for n in 1 2 3 4 5; do step "drawing-race-$n" post drawing-race.js; done
step three-d post three-d.js
for n in 1 2 3; do for case in "drag world" "drag plan" "wheel plan" "hover plan"; do set -- $case; step "recovery-$1-$2-$n" post recovery-crash.js "$1" "$2"; done; done
for n in 1 2 3; do step "layout-after-crash-$n" post layout-restart.js; done
close_session
step model-from-scratch repo tools exec --light bun -- "$ticket/bim-model-from-scratch.ts" --url http://127.0.0.1:6320 --out "$out/model-from-scratch"
step small-house repo tools exec --light bun -- "$ticket/bim-small-house.ts" --url http://127.0.0.1:6320 --out "$out/small-house"
step documents repo tools exec --light bun -- "$ticket/bim-documents.ts" --url http://127.0.0.1:6320 --out "$out/documents"
step gaps repo tools exec --light bun -- "$ticket/bim-acceptance-gaps.ts" --url http://127.0.0.1:6320 --out "$out/gaps"
stop_all
serve 6321 production || { echo "server 6321 did not start" | tee -a "$out/summary.txt"; exit 1; }
for model in empty house; do step "speed-$model" repo tools exec --light bun -- "$ticket/bim-editor-speed.ts" --url http://127.0.0.1:6321 --model "$model" --out "$out/speed-$model.json"; done
stop_all
serve 6323 production || { echo "server 6323 did not start" | tee -a "$out/summary.txt"; exit 1; }
step targets repo tools exec --light bun -- "$here/targets.ts" --url http://127.0.0.1:6323 --component "$(basename "$(dirname "$wasm")")" --out "$out/targets.json"
stop_all
cat "$out/summary.txt"
