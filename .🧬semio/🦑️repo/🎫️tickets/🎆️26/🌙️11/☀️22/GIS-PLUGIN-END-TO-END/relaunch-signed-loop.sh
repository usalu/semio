#!/usr/bin/env bash
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
source "$T/signed-retry-lib.sh"
for attempt in $(seq 1 30); do
  retry="$G/signed-retry-$$-$attempt.log"
  "$T/relaunch-signed-hub.sh" >"$retry" 2>&1; status=$?
  cat "$retry"; echo "retry-log $retry"
  output="$(cat "$retry")"
  supervisor="$(signed_attempt_supervisor_log "$output" "$G")" || exit "$status"
  verdict="$(signed_retry_disposition "$status" "$supervisor" "$G")"
  case "$verdict" in passed) exit 0;; failed|cancelled|compile-failed) [ "$status" -ne 0 ] && exit "$status"; exit 1;; esac
  digest="$(signed_attempt_digest "$output")" || exit 1
  export REUSE_DIGEST="$digest"
  echo "tooling failure attempt $attempt; retrying in 60 s"; sleep 60
done
exit 1
