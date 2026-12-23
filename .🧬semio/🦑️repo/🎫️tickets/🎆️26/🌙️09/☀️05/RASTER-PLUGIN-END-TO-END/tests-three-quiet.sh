#!/usr/bin/env bash
# 🌙️ Tests the three raster crates whose test programs need more than a normal grant, one after the other, in a quiet window.
# Usage: tests-three-quiet.sh [editor] [wire] [io]   (default: all three; RASTER_SOURCES defaults to /private/tmp/r2)
# Each crate runs twice: with the small grant, which builds and keeps the dependencies, then with the grant its link needs.
# It starts nothing while a `tests-<n>` run or the playground exists and withdraws its own queued run when one appears.
cd "$(dirname "$0")/../../../../../../.." || exit 2
ticket=$(cd "$(dirname "$0")" && pwd)
sources=${RASTER_SOURCES:-/private/tmp/r2}
manifest="$sources/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"
[ -f "$manifest" ] || { echo "no frozen sources at $sources"; exit 2; }
mkdir -p "$ticket/🗑️generated"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off RUST_MIN_STACK=67108864

first() { ps axo command | grep -E 'check-raster-crates\.sh test tests-[0-9]|dev playground|serve-raster-with-grant\.sh' | grep -qv grep; }
tree() { local child; for child in $(ps axo pid=,ppid= | awk -v parent="$1" '$2==parent{print $1}'); do tree "$child"; done; echo "$1"; }

run() {
  local memory=$1 crate=$2 log=$3 pid
  while :; do
    while first; do sleep 60; done
    repo capacity run --memory="$memory" --cpu=2 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --no-fail-fast --lib --manifest-path "$manifest" -p "$crate" > "$log" 2>&1 &
    pid=$!
    while kill -0 "$pid" 2>/dev/null; do
      if first && ! grep -aq "admitted command: 1 job(s), $memory MB" "$log"; then
        kill $(tree "$pid") 2>/dev/null; wait "$pid" 2>/dev/null; echo "$crate: gave way, queuing again"; continue 2
      fi
      sleep 15
    done
    wait "$pid"; return $?
  done
}

[ $# -gt 0 ] || set -- editor wire io
for short in "$@"; do
  case "$short" in
    editor) crate=semio-s-artifact-raster-raster-editor-tests; large=4608 ;;
    wire) crate=semio-s-artifact-raster-raster-editor-wire-tests; large=6144 ;;
    io) crate=semio-s-artifact-raster-raster-io-tests; large=6400 ;;
    *) echo "unknown crate $short"; exit 2 ;;
  esac
  free=$(df -g /private/tmp | awk 'NR==2{print $4}')
  [ "$free" -ge 15 ] || { echo "$crate: only $free GiB free, 15 needed"; exit 3; }
  log="$ticket/🗑️generated/tests-three-$short.txt"
  if run 1536 "$crate" "$log" || grep -aq '^test result' "$log"; then
    :
  else
    echo "$crate: dependencies built as far as the small grant reaches, linking with $large MB"
    run "$large" "$crate" "$log"
  fi
  echo "== $crate (log $log)"
  grep -aE '^test .*FAILED|^test result' "$log" || { echo "no test result"; grep -aE '^error|past the wait limit|admitted command' "$log" | tail -5 | cut -c1-240; }
done
