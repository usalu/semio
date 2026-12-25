#!/bin/sh
# 🧪️ Tests the engine crate and, if it passes, benchmarks it through the shared overlay build, both in one slot of the machine-wide build lock.
here="$(cd "$(dirname "$0")" && pwd)"
[ "$REWRITE_BUILD_SLOT" = held ] || { export REWRITE_BUILD_SLOT=held; exec sh "$here/../one-cargo.sh" sh "$here/test.sh" "$@"; }
logs="$here/../🗑️generated/engine"
mkdir -p "$logs"
manifest="✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.toml"
for command in ${@:-test bench}; do
  sh "$here/../gap-cargo.sh" "$command" -j 3 --manifest-path "$manifest" -p semio-s-trinity-port-graph-rewriting > "$logs/$command.log" 2>&1
  status=$?
  echo "exit $status" >> "$logs/$command.log"
  [ "$status" -eq 0 ] || exit "$status"
done
