#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$ticket/../../../../../../.." && pwd)
cd "$root" || exit 1
export SEMIO_AGENT=norm-release-independence
unset SEMIO_AGENT_SESSION
g="$ticket/🗑️generated"
snapshot=$(cat "$g/release-snapshot.path") || exit 1
[ -d "$snapshot" ] || exit 1
owner_only=
[ "${RELEASE_OWNER_ONLY:-0}" = 1 ] && owner_only=--exclude-dependencies
if [ "${RELEASE_NATIVE_OWNER:-0}" = 1 ]; then
  set -- repo "$ticket/native-exec.ts" "$root" "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/📜️script.ts" components
else
  set -- repo run workspace:components --output=stream $owner_only --
fi
NATIVE_EXEC_TARGET=workspace:components SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_COMPILER_PARALLELISM=1 SEMIO_BUILD_MODE=release \
 "$@" profile-independence norm norm-energy norm-eurocode norm-eurocode-materials norm-eurocode-structural --snapshot-root "$snapshot" > "$g/release-independence.log" 2>&1
rc=$?
echo "release-independence exit=$rc at $(date +%T)" >> "$g/release-verdicts.txt"
exit "$rc"
