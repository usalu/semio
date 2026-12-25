#!/bin/sh
# 🔒️ Usage: cargo.sh <log name> <cargo arguments...>; runs one Cargo call under the shared build slot and keeps its output in the generated folder.
here="$(cd "$(dirname "$0")" && pwd)"
log="$here/🗑️generated/$1.txt"; shift
cd "$here/../../../../../../.." || exit 1
export SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}"
lockf -k "$HOME/Library/Caches/semio-gis-build.lock" repo cargo --store=shared --configuration=prototype --parallelism=3 -- "$@" >"$log" 2>&1
status=$?; echo "exit $status" >>"$log"; exit $status
