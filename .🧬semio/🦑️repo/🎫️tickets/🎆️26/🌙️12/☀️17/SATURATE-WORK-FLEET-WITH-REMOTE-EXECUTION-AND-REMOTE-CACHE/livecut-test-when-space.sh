#!/bin/bash
# waits until the case-sensitive compiler image has >= 8.3 GiB free, then runs the LiveCut Rust test; log 🗑️generated/fanout/livecut-test.log
H="$(cd "$(dirname "$0")" && pwd)"; L="$H/🗑️generated/fanout/livecut-test.log"; cd /Users/ueli/Documents/semio || exit 2
while :; do
  free=$(df -k .cache/b/r/m | awk 'NR==2{print int($4/1048576*10)}')
  [ "${free:-0}" -ge 83 ] && break
  echo "$(date -u +%T) free ${free}/10 GiB, waiting" >> "$L"; sleep 120
done
env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo cargo --language=en --store=shared --configuration=prototype -- test --manifest-path "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/📦️packages/🦀️rust/Cargo.toml" --lib live_cut >> "$L" 2>&1
echo "exit $? $(date -u +%T)" >> "$L"
