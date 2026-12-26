#!/bin/sh
# 🪜️ Checks packages of a tree on this Mac in small, true memory requests when no worker serves: sh check-ladder.sh <tree> <name of the run> <manifest> <package …>
# Not for the hub workspace on this Mac: cargo itself takes about 1.5 GB to resolve it (24 December 17:33, ended by the warden). For the root and framework workspaces only.
# Each step compiles what fits its limit (--keep-going) and leaves heavier crates to the next; a step whose request is refused for ten minutes ends the ladder. Peaks: 🗑️generated/catalog/check-peaks.txt, logs: 🗑️generated/fleet/local-<run>-<MB>.log
T="$(cd "$(dirname "$0")" && pwd)"; C="$(cd "$T/../../../../../../../.cache/native-mcp" && pwd)"; tree="$1"; run="$2"; manifest="$3"; shift 3
packages=""; for name in "$@"; do packages="$packages -p $name"; done
export GATE_LOG="$T/🗑️generated/catalog/check-peaks.txt"; touch "$GATE_LOG"
for step in "512 380" "900 780" "1200 1050" "1536 1400"; do
  request="${step% *}"; log="$T/🗑️generated/fleet/local-$run-$request.log"; echo "== request $request MB, $(date +%T)"
  GATE_LIMIT_MB="${step#* }" NATIVE_FIRST=1 NATIVE_NEXT=-1 NATIVE_SOURCE="$tree" NATIVE_WRAPPER="$T/rustc-gate.py" NATIVE_RESERVE="$request" NATIVE_JOBS=1 NATIVE_LINK_JOBS=1 \
    sh "$T/native-cargo.sh" check --offline --keep-going --manifest-path "$manifest" $packages --target wasm32-wasip2 --target-dir "$C/models/t-check" --config "build.build-dir=\"$C/models/b-check\"" > "$log" 2>&1
  code=$?; echo "exit $code, $(date +%T), errors: $(grep -ac '^error\[' "$log"), heavy: $(grep -ac 'rustc-gate:' "$log")"
  [ "$code" -ne 0 ] || exit 0
  grep -aq 'rustc-gate:' "$log" || exit "$code"
done
