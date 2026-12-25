#!/bin/sh
# 🧪️ Runs Shooting's native Rust tests on the live tree plus a stage. Usage (repo root): sh <this file> <stage folder> [cargo arguments]
stage="$1"; shift
ticket="$(cd "$(dirname "$0")" && pwd)"
log="$ticket/🗑️generated/native-tests.log"
set -- test --no-fail-fast --manifest-path "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.toml" -p semio-s-artifact-shooting-shooting-shooting -p semio-s-artifact-shooting-shooting-tests-dims-sun -p semio-s-artifact-shooting-shooting-tests -p semio-s-artifact-shooting-shooting-mut-family -p semio-s-artifact-shooting-shooting-set-active-asset "$@"
repo --language=en stage cargo "$stage" --store=shared --configuration=prototype -- "$@" > "$log" 2>&1
code=$?
echo "native tests exit $code ($(date +%T))" | tee -a "$log"
exit $code
