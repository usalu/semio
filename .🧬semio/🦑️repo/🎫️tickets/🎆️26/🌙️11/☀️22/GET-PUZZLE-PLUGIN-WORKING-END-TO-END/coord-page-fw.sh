#!/usr/bin/env bash
T="$(cd "$(dirname "$0")" && pwd)"; R="$T/🗑️generated/l3d5-fw.sh"; cd /home/deck/semio
export SEMIO_NATIVE_CARGO_JOBS=2
for a in "-p semio-framework-value-retirement" "-p semio-framework-value-retained-clone --test original-paged-clone" "-p semio-framework-value-clone-source --lib"; do timeout 5000 bash "$R" $a --no-fail-fast; echo "RC-[$a]:$?"; done
