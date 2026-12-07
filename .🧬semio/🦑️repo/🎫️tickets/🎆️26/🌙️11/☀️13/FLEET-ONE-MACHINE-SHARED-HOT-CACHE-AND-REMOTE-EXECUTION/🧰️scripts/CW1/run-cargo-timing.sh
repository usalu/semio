#!/bin/zsh
# usage: run-cargo.sh <overlay-root> <outside-manifest> <log> [cargo subcommand args]  (private overlay door, machine state of live, as the land gate)
OV=$1; M=$2; L=$3; shift 3
cd "$OV" && env SEMIO_WORKSPACE_ROOT="$OV" SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Documents/semio/.cache SEMIO_LAND_LANE=CW1 SEMIO_CARGO_TIMING=1 SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- ${@:-check} --manifest-path "$M" > "$L" 2>&1
echo "exit=$?" >> "$L"
