#!/bin/sh
cd "$(dirname "$0")/../../../../../../.." || exit 1
[ -f AGENTS.md ] || { echo "checkout root not found from $0" >&2; exit 1; }
export SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}" SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_LAND_CACHE= SEMIO_DIAGNOSTICS=timing SEMIO_SOURCE_SNAPSHOT_PROGRESS=1 SEMIO_BUILD_BUDGET_MS=0 CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
exec repo ./📜️script.ts dev playground stdio-pdf-1-7 react prototype "--source-cut${1:+=$1}"
