#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$ticket/../../../../../../.." && pwd)
cd "$root" || exit 1
export SEMIO_AGENT=norm-release-build
unset SEMIO_AGENT_SESSION
mkdir -p "$ticket/🗑️generated"
snap="$ticket/🗑️generated/release-snapshot.path"
rm -f "$snap"
g="$ticket/🗑️generated"
if [ -n "${RELEASE_SNAPSHOT:-}" ]; then
  snapshot=$RELEASE_SNAPSHOT
else
  repo "$root/🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/📜️script.ts" capture --workspace="$root" > "$g/release-snapshot.json" 2> "$g/release-snapshot.log" &&
    snapshot=$(python3 -c 'import json,sys; print(json.loads(open(sys.argv[1]).read().strip().splitlines()[-1])["root"])' "$g/release-snapshot.json" 2>> "$g/release-snapshot.log")
fi
if [ -z "$snapshot" ] || [ ! -d "$snapshot" ]; then
  echo "release-snapshot exit=1 at $(date +%T)" >> "$g/release-verdicts.txt"
  exit 1
fi
repo "$ticket/verify-norm-source-cohort.ts" --hold-for "${RELEASE_SNAPSHOT_OWNER:-$$}" "$snapshot" >> "$g/release-snapshot.log" 2>&1 || exit 1
printf '%s\n' "$snapshot" > "$snap" || exit 1
echo "release-snapshot $snapshot at $(date +%T)" >> "$g/release-verdicts.txt"
owner_only=
[ "${RELEASE_OWNER_ONLY:-0}" = 1 ] && owner_only=--exclude-dependencies
profile=${RELEASE_COMPONENT_PROFILE:-release}
facet=browser
[ "$profile" = prototype ] && facet=model
if [ "${RELEASE_NATIVE_OWNER:-0}" = 1 ]; then
  set -- repo "$ticket/native-exec.ts" "$root" "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/📜️script.ts" components
else
  set -- repo run workspace:components --output=stream $owner_only --
fi
n=0
while :; do
n=$((n+1))
NATIVE_EXEC_TARGET=workspace:components SEMIO_OFFLOAD=${RELEASE_OFFLOAD:-never} SEMIO_UNIT_CACHE_REMOTE=${RELEASE_UNIT_CACHE_REMOTE:-on} SEMIO_REMOTE_CACHE_ACCESS=read-only SEMIO_REMOTE_CACHE_UPLOAD=false SEMIO_COMPILER_PARALLELISM=${RELEASE_PARALLELISM:-1} SEMIO_BUILD_MODE="$profile" \
 "$@" describe ${RELEASE_COMPONENTS:-norm norm-energy norm-eurocode norm-eurocode-materials norm-eurocode-structural} --profile "$profile" --facet "$facet" --snapshot-root "$snapshot" --minimum-lane-free $((8*1024*1024*1024)) > "$g/$profile-live-build.log" 2>&1
rc=$?
echo "$profile-live-build exit=$rc at $(date +%T)" >> "$g/release-verdicts.txt"
[ $rc -eq 75 ] && [ $n -lt 4 ] || break
done
exit "$rc"
