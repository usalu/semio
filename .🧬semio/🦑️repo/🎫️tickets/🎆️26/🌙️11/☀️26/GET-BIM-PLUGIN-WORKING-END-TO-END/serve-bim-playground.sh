#!/bin/sh
T="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$T/🗑️generated/s2"
cd "$T/../../../../../../.." || exit 1
SEMIO_FLEET_FETCH=off SEMIO_HOST_CAPACITY_PRIORITY=interactive SEMIO_DEV_STALE_COMPONENT_POLICY="${SEMIO_DEV_STALE_COMPONENT_POLICY:-refuse}" SEMIO_VITE_HMR=0 SEMIO_LANGUAGE=en exec repo ./📜️script.ts dev playground bim react prototype > "$T/🗑️generated/s2/playground.log" 2>&1
