#!/bin/zsh
# 🛬️ Post-landing reads of flight 82: mesh gate verbs per origin, output to 🗑️generated/fly82/post/.
D="$HOME/Library/Application Support/semio/fleet/mesh"
RT=$(cat "$D/runtime")
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fly82/post"
mkdir -p "$G"
call() { peer=$1; shift; "$RT" "$D/mesh.mjs" call "$peer" "$@"; }
for o in "$@"; do :; done
case "$1" in
 restart) for m in m03 m08 m12 m14 m15; do echo "== $m $(date +%H:%M:%S)"; call g1-$m restart-replica 2>&1 | head -c 600; echo; done ;;
 status) for m in "${@:2}"; do echo "== $m"; call g1-$m status > "$G/status-$m.json" 2>&1; head -c 300 "$G/status-$m.json"; echo; done ;;
 *) call "$@" ;;
esac
