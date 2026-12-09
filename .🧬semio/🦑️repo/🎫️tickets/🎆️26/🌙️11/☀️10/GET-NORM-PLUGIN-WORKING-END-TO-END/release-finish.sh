#!/bin/sh
# usage: RELEASE_SNAPSHOT=<root> release-finish.sh ; retries the full native repo install every 30 min until `repo components` exists, then holds the host, builds the last release component (norm) and runs the release suite and profile-independence check
ticket=$(cd "$(dirname "$0")" && pwd)
g="$ticket/🗑️generated"
v="$g/release-verdicts.txt"
root=$(cd "$ticket/../../../../../../.." && pwd)
cd "$root" || exit 1
export SEMIO_AGENT=norm-maintenance SEMIO_OFFLOAD=distribute
unset SEMIO_AGENT_SESSION
until repo components --help >/dev/null 2>&1; do
  repo run repo-mcp:install > "$g/native-install.log" 2>&1
  echo "native-install exit=$? at $(date +%T): $(grep -m1 -oE 'exceeds its source boundary[^,]*|Internal error: [^(]*' "$g/native-install.log")" >> "$v"
  repo components --help >/dev/null 2>&1 && break
  sleep 1800
done
echo "native repo with components verb available at $(date +%T)" >> "$v"
touch "$g/HOLD-HEAVY"
until [ "$(timeout 60 repo capacity status 2>/dev/null | grep -cE '^\[capacity\]   running .*(cargo-orchestration|test-file|cargo):')" -le 1 ]; do sleep 30; done
RELEASE_NATIVE=1 RELEASE_COMPONENTS=norm RELEASE_COMPONENT_ORDER=norm "$ticket/release-under-hold.sh"
