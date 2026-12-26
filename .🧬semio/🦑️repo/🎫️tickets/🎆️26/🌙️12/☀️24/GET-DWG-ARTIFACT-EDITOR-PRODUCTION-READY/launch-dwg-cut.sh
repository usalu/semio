#!/bin/sh
# 🖊️ The DWG editor's dev server from the repository's own source cut, in the compiler and cache images already mounted for this checkout.
# The cut builds the components the variant declares (`components` in its contribution schema), not the production plugins.
# Usage: launch-dwg-cut.sh [digest of a retained cut]     PROFILE=prototype (default) or release     DRY_RUN=1 prints the command
cd "$(dirname "$0")/../../../../../../.." || exit 1
[ -f AGENTS.md ] || { echo "checkout root not found from $0" >&2; exit 1; }
# A machine state directory of its own would mount a second set of images.
unset SEMIO_MACHINE_STATE_DIRECTORY
PROFILE="${PROFILE:-prototype}"
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_LAND_CACHE= SEMIO_OWNER_POOL=off SEMIO_VITE_HMR=0 SEMIO_BUILD_BUDGET_MS=0 SEMIO_DIAGNOSTICS=timing SEMIO_SOURCE_SNAPSHOT_PROGRESS=1 CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
set -- ./📜️script.ts dev playground stdio-dwg-ac1024 react "$PROFILE" "--source-cut${1:+=$1}"
[ -n "${DRY_RUN:-}" ] && { echo "repo $*"; exit 0; }
free=$(df -g . | awk 'END{print $4}')
[ "$free" -ge 16 ] || { echo "only ${free} GiB free; the build may add 6 GiB and 12 GiB must stay free" >&2; exit 1; }
exec repo "$@"
