#!/bin/sh
cd "$(dirname "$0")/../../../../../../.." || exit 1
[ -f AGENTS.md ] || { echo "checkout root not found from $0" >&2; exit 1; }
export SEMIO_MACHINE_STATE_DIRECTORY="${SEMIO_MACHINE_STATE_DIRECTORY:-$HOME/Library/Caches/semio/state/3f08bbea}" SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_LAND_CACHE= SEMIO_DIAGNOSTICS=timing SEMIO_SOURCE_SNAPSHOT_PROGRESS=1 SEMIO_BUILD_BUDGET_MS=0 CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
exec repo ./📜️script.ts dev playground stdio-pdf-1-7 react prototype \
  --published-emitter 01cab708c5dfbaecdc2f87f6bab1734288259a558cfe4dd59df38fbaa4367d2d:e32de85b3eff2eaaaa38dcd95814b15362fa6b48277ccb564b2a7a11f00a027a:0a67d32d5e819ed95eef4fe346c6f0831285d57f4ae09beb5568400e9760589c \
  --source-cut=13ee575350f4e6c654fdd88babbdbf1c5068f5eb2dc16911db90cfbffd41cd09
