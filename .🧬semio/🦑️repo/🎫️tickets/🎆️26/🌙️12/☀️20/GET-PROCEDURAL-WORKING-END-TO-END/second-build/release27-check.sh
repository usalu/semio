#!/bin/bash
# 🛰️ Sends the release tree to a fleet worker and checks one workspace's packages for wasm32-wasip2, at background priority, one request at a time. Usage: release27-check.sh <name> <workspace> <crate>[,<crate>...]
set -u
here="$(cd "$(dirname "$0")" && pwd)"; ticket="$(dirname "$here")"; root="$(cd "$ticket/../../../../../../.." && pwd)"; cd "$root" || exit 1
export SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype SEMIO_REPO_SELF_REINSTALL=off SEMIO_HOST_CAPACITY_PRIORITY=background
out=".cache/f/remote-operations/release27/$1"; mkdir -p "$out"
exec repo fleet run --on "${WORKER:-any}" --memory="${MEMORY:-3000}" --language=en cargo carried --source="${SOURCE:-$(cat "$here/release27.txt")}" --action=check --configuration=prototype --target=wasm32-wasip2 --packages="$3" --lib --output="$out" "$2"
