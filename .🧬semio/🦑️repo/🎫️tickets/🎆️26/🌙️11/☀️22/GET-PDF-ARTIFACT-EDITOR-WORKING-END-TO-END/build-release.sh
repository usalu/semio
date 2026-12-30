#!/bin/sh
# Builds, stages, audits and seals one PDF site from the live tree: build-release.sh <capture> <site>. Run from the repository root.
T="$(cd "$(dirname "$0")" && pwd)"
export SEMIO_LANGUAGE=en PDF_COMPONENT_JOBS=1 PDF_COMPONENT_FINAL_LTO=off PDF_SNAPSHOT_CODEGEN_UNITS=32
exec repo tools exec --light node -- "$T/build-current-release.cjs" "$1" "$2" --native-compiler-admission > "$T/🗑️generated/$1-run.log" 2>&1
