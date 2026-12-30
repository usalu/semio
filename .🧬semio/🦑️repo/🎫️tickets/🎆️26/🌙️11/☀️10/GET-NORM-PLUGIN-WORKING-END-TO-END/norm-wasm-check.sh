#!/bin/sh
# 🕸️ norm-wasm-check.sh [component…]: a release `check` of the norm components for wasm32-wasip2 with the frozen sources, one after another; after all pass, one real link of one component if the disk allows.
# 🗒️ Queue line: `shared wasm-check` (norm-frozen-build.sh hands over). Components are suffixes of semio-hub-; arguments replace the list. NORM_PRINT=1 only prints the commands.
# 🧊️ Every call builds in its own isolated store (a folder of the mounted cache image, removed afterwards): no lane is born, taken or evicted (a new lane needs far more free disk than there is, and p871e8 stays untouched). Finished units stay in the unit store.
# 💽️ Below WASM_FLOOR_MB (27500) free nothing starts and the running call is ended. The link needs WASM_BUILD_ROOM_MB (5000) above the floor; WASM_BUILD names its component, `none` leaves it out.
# 🧠️ WASM_MEMORY (4400) MB booked, WASM_PARALLELISM (2) units at once: a unit of 3 GB fits beside a small one. NORM_MEMORY and NORM_PARALLELISM of the queue do not apply.
# @see ./release-plan-2026-12-23.md
set -u
here=$(cd "$(dirname "$0")" && pwd)
manifest="$HOME/norm-frozen/🌎️hub/Cargo.toml"
[ -f "$manifest" ] || { echo "no frozen tree: $manifest" >&2; exit 2; }
[ $# -gt 0 ] || set -- norm norm-energy norm-eurocode norm-eurocode-materials norm-eurocode-structural
memory=${WASM_MEMORY:-4400}; width=${WASM_PARALLELISM:-2}; floor=${WASM_FLOOR_MB:-27500}; room=${WASM_BUILD_ROOM_MB:-5000}; linked=${WASM_BUILD:-norm-energy}
cd "$here/../../../../../../.." || exit 2
export SEMIO_OFFLOAD=never SEMIO_OFFLOAD_FLEET_FIRST=off SEMIO_FLEET_FETCH=off SEMIO_REMOTE_CACHE_UPLOAD=false SEMIO_REPO_SELF_REINSTALL=off CARGO_NET_OFFLINE=true
free_mb() { df -m "$HOME" | awk 'END{print $4}'; }
cargo_repo() { repo cargo --store=shared --configuration=release --parallelism=1 --language=en -- "$@"; }
check() { echo "check -p semio-hub-$1 --lib --target wasm32-wasip2 --locked --keep-going"; }
link() { echo "rustc -p semio-hub-$1 --lib --target wasm32-wasip2 --locked --crate-type cdylib"; }
booked="repo capacity run --memory=$memory --cpu=4 -- repo cargo --store=isolated --configuration=release --parallelism=$width --language=en --"
if [ -n "${NORM_PRINT:-}" ]; then
  for name in "$@"; do echo "$booked $(check "$name") --manifest-path $manifest"; done
  [ "$linked" = none ] || echo "if all pass and $((floor + room)) MB are free: $booked $(link "$linked") --manifest-path $manifest"
  exit 0
fi
sh "$here/ensure-store-mounted.sh"
if ! cargo_repo metadata --offline --locked --format-version 1 --manifest-path "$manifest" >/dev/null 2>&1; then
  cargo_repo update --workspace --offline --manifest-path "$manifest" || true
  cargo_repo metadata --offline --locked --format-version 1 --manifest-path "$manifest" >/dev/null || { echo "[wasm-check] the Hub lock does not fit the frozen state" >&2; exit 2; }
  echo "[wasm-check] Hub lock fitted to the frozen state (frozen tree only)"
fi
work=$(mktemp -d); pid=; failed=0
keep_units() { find .cache/b/r/m/u/l -maxdepth 7 -type d -name fingerprint -exec sh -c 'for d; do touch "$d/semio-used"; done' _ {} + 2>/dev/null || true; }
finish() { [ -z "$pid" ] || kill -TERM "$pid" 2>/dev/null; keep_units; rm -rf "$work"; }
trap finish EXIT
trap 'exit 143' INT TERM
run() {
  label=$1; shift
  have=$(free_mb)
  [ "$have" -ge "$floor" ] || { echo "[wasm-check] $label: not started, $have MB free, floor $floor"; return 3; }
  echo "[wasm-check] $label: start $(date +%T), $have MB free"
  : > "$work/log"; seen=0; low=$have; stopped=0; began=$(date +%s)
  $booked "$@" --manifest-path "$manifest" > "$work/log" 2>&1 &
  pid=$!
  while kill -0 "$pid" 2>/dev/null; do
    sleep 15
    total=$(wc -l < "$work/log"); [ "$total" -le "$seen" ] || sed -n "$((seen + 1)),${total}p" "$work/log"; seen=$total
    have=$(free_mb); [ "$have" -ge "$low" ] || low=$have
    [ "$have" -ge "$floor" ] || [ "$stopped" -eq 1 ] || { echo "[wasm-check] $label: $have MB free, ending this call"; kill -TERM "$pid" 2>/dev/null; stopped=1; }
  done
  code=0; wait "$pid" || code=$?; pid=
  sed -n "$((seen + 1)),\$p" "$work/log"
  echo "[wasm-check] $label: exit $code after $(($(date +%s) - began)) s, lowest $low MB free, $(free_mb) MB free now" | tee -a "$work/summary"
  [ "$stopped" -eq 0 ] || return 3
  return "$code"
}
for name in "$@"; do
  code=0; run "$name" $(check "$name") || code=$?
  [ "$code" -ne 3 ] || { failed=$((failed + 1)); break; }
  [ "$code" -eq 0 ] || failed=$((failed + 1))
done
if [ "$failed" -eq 0 ] && [ "$linked" != none ]; then
  have=$(free_mb)
  if [ "$have" -ge $((floor + room)) ]; then
    run "$linked link" $(link "$linked") || failed=$((failed + 1))
  else
    echo "[wasm-check] link of $linked left out: $have MB free, needs $((floor + room))" | tee -a "$work/summary"
  fi
fi
cat "$work/summary" 2>/dev/null
[ "$failed" -eq 0 ]
