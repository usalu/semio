#!/bin/bash
# 🧩️ Builds, describes and packages one group of components on the kept source copy. Usage: [MEMORY=<base grant MB>] [ATTEMPTS=<n>] describe-group.sh <log> <component>...
# MEMORY: a component's final link grows the grant unit by unit (draw about 4100 MB, procedural about 4600 MB); start it small (768) with idle graph services stopped, so the growth fits.
set -u
ticket="$(cd "$(dirname "$0")" && pwd)"; cd "$ticket/../../../../../../.." || exit 1
log="$1"; shift; kept="$(cat "$ticket/🗑️generated/snapshot-taken")"; mkdir -p "${kept%/*}/.holders/${kept##*/}"; : > "${kept%/*}/.holders/${kept##*/}/$$"
export SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype SEMIO_REPO_SELF_REINSTALL=off SEMIO_OFFLOAD="${OFFLOAD:-never}" SEMIO_HOST_CAPACITY_PRIORITY=interactive SEMIO_SOURCE_SNAPSHOT_OWNER=$$ SEMIO_OWNED_SOURCE_SNAPSHOT="$kept"
for attempt in $(seq 1 ${ATTEMPTS:-3}); do
  repo capacity run --memory=${MEMORY:-1664} --cpu=3 -- repo ./📜️script.ts components describe "$@" --profile prototype --snapshot-root "$kept" > "$log" 2>&1; status=$?
  [ $status = 75 ] || grep -qE 'NOT RUN \(capacity|Capacity execution failed|host warden cancelled|cannot be granted and no fleet placement|preparation-custody-changed|TOML Parse error|CargoLockRefused' "$log" || break
  sleep 30
done
echo "GROUP $* exit $status $(date +%T)"; grep -E '(^|: )error(\[|:)|storage refused' "$log" | head -2 | cut -c1-400
exit $status
