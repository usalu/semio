#!/usr/bin/env bash
cd "$(dirname "$0")/../../../../../../.." || exit 2
sources=${1:-$PWD}
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off
before=none
for attempt in $(seq 1 30); do
  log=$(mktemp)
  repo capacity run --memory=1536 --cpu=4 -- repo cargo --store=shared --configuration=prototype --parallelism=4 -- check --workspace --all-targets --keep-going --manifest-path "$sources/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml" 2>&1 | tee "$log"
  rc=${PIPESTATUS[0]}
  errors=$(grep -aE '^error(\[E|: )' "$log" | grep -av 'could not compile' | sort -u)
  rm -f "$log"
  echo "attempt $attempt rc=$rc errors=$(printf '%s' "$errors" | grep -c '')"
  [ "$rc" -eq 0 ] && break
  [ -n "$errors" ] && [ "$errors" = "$before" ] && break
  before=${errors:-none}
  sleep 10
done
echo "end rc=$rc"
