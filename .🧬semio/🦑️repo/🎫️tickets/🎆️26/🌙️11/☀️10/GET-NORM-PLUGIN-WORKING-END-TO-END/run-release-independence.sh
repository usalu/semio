#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$ticket/../../../../../../.." && pwd)
cd "$root" || exit 1
export SEMIO_AGENT=norm-release-independence
unset SEMIO_AGENT_SESSION
g="$ticket/🗑️generated"
SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_COMPILER_PARALLELISM=1 NATIVE_EXEC_TARGET=workspace:components SEMIO_BUILD_MODE=release \
 repo capacity run --memory=2048 --cpu=1 -- repo "$ticket/native-exec.ts" "$root" ./📜️script.ts components profile-independence norm norm-energy norm-eurocode norm-eurocode-materials norm-eurocode-structural --snapshot-root "$(cat "$g/release-snapshot.path")" > "$g/release-independence.log" 2>&1
echo "release-independence exit=$? at $(date +%T)" >> "$g/release-verdicts.txt"
