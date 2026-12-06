#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$ticket/../../../../../../.." && pwd)
cd "$root" || exit 1
export SEMIO_AGENT=norm-release-build
unset SEMIO_AGENT_SESSION
mkdir -p "$ticket/🗑️generated"
snap="$ticket/🗑️generated/release-snapshot.path"
rm -f "$snap"
n=0
first=$(($(date +%s)*1000))
since=""
[ "${SEMIO_CAPACITY_QUEUED_SINCE:-}" = 1 ] && since="--queued-since=$first"
while :; do
n=$((n+1))
g="$ticket/🗑️generated"
SEMIO_AGENT=norm-release-build repo capacity run --memory=1024 --cpu=1 -- repo "$root/🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/📜️script.ts" capture --workspace="$root" > "$g/release-snapshot.json" 2> "$g/release-snapshot.log"
python3 -c 'import json,sys;print(json.loads(open(sys.argv[1]).read().strip().splitlines()[-1])["root"])' "$g/release-snapshot.json" > "$snap" 2>>"$g/release-snapshot.log" || { echo "release-snapshot exit=1 at $(date +%T)" >> "$g/release-verdicts.txt"; exit 1; }
snapshot=$(cat "$snap")
echo "release-snapshot $snapshot at $(date +%T)" >> "$ticket/🗑️generated/release-verdicts.txt"
SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_COMPILER_PARALLELISM=1 NATIVE_EXEC_TARGET=workspace:components SEMIO_BUILD_MODE=release \
 repo capacity run --memory=4096 --cpu=1 $since -- repo "$ticket/native-exec.ts" "$root" ./📜️script.ts components describe norm norm-energy norm-eurocode norm-eurocode-materials norm-eurocode-structural --profile release --facet browser --snapshot-root "$snapshot" --minimum-lane-free $((8*1024**3)) > "$ticket/🗑️generated/release-live-build.log" 2>&1
rc=$?
echo "release-live-build exit=$rc at $(date +%T)" >> "$ticket/🗑️generated/release-verdicts.txt"
[ $rc -eq 75 ] && [ $n -lt 4 ] || break
done
