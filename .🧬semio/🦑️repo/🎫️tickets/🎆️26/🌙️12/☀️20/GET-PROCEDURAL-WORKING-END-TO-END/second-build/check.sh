#!/bin/bash
# 🔎️ First compile check of the sealed release capture on this Mac: the procedural hub component, then the draw extension, wasm32-wasip2, prototype. Ends the fleet retries. Usage: check.sh
set -u
here="$(cd "$(dirname "$0")" && pwd)"; ticket="$(dirname "$here")"; root="$(cd "$ticket/../../../../../../.." && pwd)"; cd "$root" || exit 1
kept="$(cat "$here/release27-sealed.txt" 2>/dev/null)"; [ -f "$kept/.snapshot.rows" ] || { echo "not sealed yet" >&2; exit 2; }
export SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off
: > "$here/local-check-started"
bash "$ticket/hold-copy.sh" "$kept" & hold=$!; trap 'kill $hold 2>/dev/null' EXIT
python3 "$ticket/check-from-capture.py" rebase "$kept" || exit 1
status=0
repo cargo --store=shared --configuration=prototype -- check --keep-going --locked --lib --target wasm32-wasip2 --manifest-path "$kept/🌎️hub/Cargo.toml" -p semio-hub-procedural-component || status=1
repo cargo --store=shared --configuration=prototype -- check --keep-going --locked --lib --target wasm32-wasip2 --manifest-path "$kept/✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/Cargo.toml" -p semio-s-plugin-flow-draw-component || status=1
exit $status
