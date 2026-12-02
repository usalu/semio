#!/bin/sh
# Usage: views-run.sh <log>. Reruns the view-settle test until the shared build tool stops failing on a concurrently regenerated dependency directory.
cd "$(git rev-parse --show-toplevel)" || exit 2
log=$1
for attempt in 1 2 3 4 5 6 7 8 9 10; do
  while pgrep -x cargo >/dev/null || pgrep -x rustc >/dev/null; do sleep 20; done
  SEMIO_SOURCE_SNAPSHOT_MODE=off repo cargo --store=shared --configuration=prototype -- test --manifest-path "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml" -p semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests -- window_view_actions_settle --test-threads=1 2>&1 | grep -v '^\[script\] {' > "$log"
  grep -q "^Internal error: \|Cannot find module\|^Unexpected error: lstat\|kept changing in all" "$log" || break
  sleep 120
done
echo DONE >> "$log"
