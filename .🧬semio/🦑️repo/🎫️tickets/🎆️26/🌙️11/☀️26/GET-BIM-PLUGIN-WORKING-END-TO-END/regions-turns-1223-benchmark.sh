#!/usr/bin/env bash
# ⏱️ Region benchmark before and after the retirement change, back to back. Run from the repository root with a compile slot.
# Takes the change out of the live tree for the "before" runs and always puts it back.
set -euo pipefail
ticket="$(cd "$(dirname "$0")" && pwd)"
change="$ticket/regions-turns-1223-live-change-only.patch"
out="$ticket/🗑️generated/regions-turns"
mkdir -p "$out"
run() {
  for i in 1 2 3; do
    repo cargo --store=shared --configuration=release --parallelism=1 --language=en -- test -p semio-framework-2d-regions -- --ignored --nocapture region_turns_benchmark > "$out/$1-$i.log" 2>&1 || { tail -20 "$out/$1-$i.log"; exit 1; }
    grep -E "^(rooms|section)" "$out/$1-$i.log" | sed "s/^/$1 $i  /"
  done
  uptime
}
patch -p1 -R -f -i "$change"
trap 'patch -p1 -N -f -i "$change"' EXIT
run before
patch -p1 -N -f -i "$change"
trap - EXIT
run after
