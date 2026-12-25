#!/bin/sh
# 🔏️ Refreshes the lock files of the given live Cargo workspaces offline, one after the other: lock-refresh.sh <workspace folder>...
here=$(cd "$(dirname "$0")" && pwd); cd "$here/../../../../../../.." || exit 2
export SEMIO_REMOTE_CACHE_UPLOAD=false
log="$here/🗑️generated/rust/lock-refresh.log"
for workspace in "$@"; do
  for round in 1 2 3 4 5 6; do
    repo cargo --store=shared --configuration=prototype --language=en -- update --workspace --offline --manifest-path "$workspace/Cargo.toml" > "$log" 2>&1
    code=$?
    [ $code = 75 ] || break
  done
  echo "$code $workspace"
  [ $code = 0 ] || grep -E '^error|rror:|Caused|failed|no matching' -A3 "$log" | head -12 | cut -c1-300
done
