#!/usr/bin/env bash
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
source "$T/signed-retry-lib.sh"
supervisor="$(signed_attempt_supervisor_log "supervisor-log ${1:-}" "$G")" || exit 1
while [ ! -f "$supervisor.status" ]; do
  [ -f "$supervisor.pid" ] || exit 1
  read -r pid <"$supervisor.pid"
  kill -0 "$pid" 2>/dev/null || exit 1
  sleep 15
done
read -r status <"$supervisor.status"
[[ "$status" =~ ^[0-9]+$ ]] || exit 1
verdict="$(signed_retry_disposition "$status" "$supervisor" "$G")"
case "$verdict" in passed) exit 0;; failed|cancelled|compile-failed) [ "$status" -ne 0 ] && exit "$status"; exit 1;; esac
read -r digest <"$supervisor.digest" || exit 1
signed_digest_valid "$digest" || exit 1
REUSE_DIGEST="$digest" exec "$T/relaunch-signed-loop.sh"
