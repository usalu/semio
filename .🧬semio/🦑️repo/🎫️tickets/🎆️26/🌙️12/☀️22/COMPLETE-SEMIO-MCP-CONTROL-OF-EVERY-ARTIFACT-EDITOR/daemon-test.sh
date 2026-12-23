#!/bin/bash
# 🛰️ Local turn of the replication fix: check the replica daemon crate and its direct users, then its lib tests, from the clone .cache/native-mcp/daemon-src with an own target (at most 30 min). Run: NATIVE_FIRST=1 NATIVE_NEXT=5 NATIVE_MEMORY=2048 sh native-cargo.sh --hold sh daemon-test.sh
[ -n "$DAEMON_TEST_BASH" ] || DAEMON_TEST_BASH=1 exec /bin/bash "$0" "$@"
unset DAEMON_TEST_BASH SEMIO_HOST_CAPACITY_GRANT SEMIO_HOST_CAPACITY_PLAN SEMIO_FLEET_ENTRY SEMIO_FLEET_BOOT_ROOT
ROOT=/Users/ueli/Documents/semio
cd "$ROOT" || exit 1
C="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
W="$ROOT/.cache/native-mcp/daemon-test"; mkdir -p "$W/tmp" "$W/artifacts"
export PATH="$C:$PATH" RUSTC="$C/rustc" RUSTC_WRAPPER= CARGO_BUILD_RUSTC="$C/rustc" CARGO_BUILD_RUSTC_WRAPPER=
export CARGO_HOME="$ROOT/.cache/native-mcp/home" CARGO_TARGET_DIR="$W/t" CARGO_BUILD_BUILD_DIR="$W/b" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 SEMIO_LANGUAGE=en SEMIO_TEST_ARTIFACT_DIR="$W/artifacts"
LOG="$ROOT/.cache/native-mcp/daemon-test.log"; : > "$LOG"
deadline=$(($(date +%s) + 1800))
step() {
  echo "== $(date +%T) $*" >> "$LOG"
  while :; do
    repo capacity run --memory=2048 --cpu=2 -- env TMPDIR="$W/tmp" "$C/cargo" -Zunstable-options -C "$ROOT/.cache/native-mcp/daemon-src" "$@" --offline --jobs 2 >> "$LOG" 2>&1 &
    pid=$!
    while kill -0 "$pid" 2>/dev/null; do
      [ "$(date +%s)" -lt "$deadline" ] && [ "$(df -m /System/Volumes/Data | awk 'END {print $4}')" -gt 6144 ] || { echo "== stopped: 30 min or disk limit" >> "$LOG"; kill "$pid"; wait "$pid"; return 124; }
      sleep 2
    done
    wait "$pid"; code=$?
    { [ "$code" -eq 75 ] && [ "$(date +%s)" -lt "$deadline" ]; } || break
    sleep 10
  done
  echo "== $(date +%T) exit $code" >> "$LOG"; return "$code"
}
step check -p semio-framework-replica-daemon --lib --tests && step check -p semio-framework-repo-cli-replica-verbs -p semio-framework-repo-cli-replica-verbs-conformance && step test -p semio-framework-replica-daemon --lib
