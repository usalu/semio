#!/bin/sh
cd "/Users/ueli/Documents/semio" || exit 2
S=/private/tmp/claude-501/s/021920679700/scratchpad
export SEMIO_REPO_SELF_REINSTALL=off CARGO_HOME=$S/cargo-home SEMIO_NATIVE_TARGET=$S/native CARGO_RESOLVER_LOCKFILE_PATH=$S/native/lock/Cargo.lock
export SEMIO_TEST_ARTIFACT_DIR="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/🗑️generated/test-artifacts/$$"
cleanup() { rm -rf "$SEMIO_TEST_ARTIFACT_DIR"; rmdir "${SEMIO_TEST_ARTIFACT_DIR%/*}" 2>/dev/null; }
trap cleanup EXIT; trap 'exit 130' INT; trap 'exit 143' TERM
mkdir -p "$SEMIO_TEST_ARTIFACT_DIR" "$S/native/lock"; cp Cargo.lock "$CARGO_RESOLVER_LOCKFILE_PATH"
O="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/🗑️generated"; mkdir -p "$O"; L="$O/$1.log"; shift
[ $# -gt 0 ] || { echo "no crate named"; exit 2; }
P=""; for c in "$@"; do P="$P -p semio-framework-$c"; done
sh "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-ANDROID-APP-FOR-THE-REPO-DASHBOARD/gateway-native.sh" test --offline --no-fail-fast -j "${JOBS:-1}" $P > "$L" 2>&1; echo "rc=$?"
grep -A9 -E "^error(\[|:)" "$L" | head -70 | cut -c1-240
grep -E "memory guard|^test .*FAILED" "$L" | cut -c1-200
grep -A8 "panicked at" "$L" | cut -c1-500 | head -60
grep "^test result" "$L" | awk '{p+=$4;f+=$6;i+=$8} END {print p+0" passed",f+0" failed",i+0" ignored"}'
