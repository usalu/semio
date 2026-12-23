#!/bin/bash
# 🧳️ Stands in for native-cargo.sh (MODEL_CARGO of native-models.mjs) when a fleet worker already built the component: answers the component build with the returned file in Cargo's JSON form and passes every other build (the descriptor emitter) to native-cargo.sh.
# FLEET_COMPONENTS=<folder of fleet-wave.mjs>; the package named by -p selects <folder>/<package>/wasm32-wasip2/prototype/<crate>.wasm. A copy is handed out, because the packing step deletes the file it was given.
set -eu
ticket="$(cd "$(dirname "$0")" && pwd)"; package=""; manifest=""; target=""; previous=""
for word in "$@"; do
  case "$previous" in -p) package="$word";; --manifest-path) manifest="$word";; --target) target="$word";; esac
  previous="$word"
done
[ "$target" = wasm32-wasip2 ] || exec bash "$ticket/native-cargo.sh" "$@"
[ -z "${NATIVE_SKIP_CRATE:-}" ] || exit 0
crate="$(printf %s "$package" | tr - _)"
built="${FLEET_COMPONENTS:?}/$package/wasm32-wasip2/prototype/$crate.wasm"
[ -f "$built" ] || { echo "no component of $package from the fleet: $built" >&2; exit 1; }
copy="$FLEET_COMPONENTS/$package/packing.wasm"; cp "$built" "$copy"
exec python3 - "$FLEET_COMPONENTS/$package/manifest.txt" "$copy" <<'P'
import json, sys
print(json.dumps({"reason": "compiler-artifact", "manifest_path": open(sys.argv[1], encoding="utf8").read(), "filenames": [sys.argv[2]]}))
P
