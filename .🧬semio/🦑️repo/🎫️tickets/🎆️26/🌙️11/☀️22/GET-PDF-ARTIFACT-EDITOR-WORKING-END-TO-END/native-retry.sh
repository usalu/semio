#!/bin/sh
# usage: native-retry.sh <log> <crate> [filter...]; retries while repo infrastructure (install, peer repo-cli compile errors, capacity) refuses, stops on a cargo test verdict or a compile error outside the repo CLI
log="$1"; shift
for attempt in $(seq 1 12); do
  "$(dirname "$0")/native-failures.sh" "$@" > "$log" 2>&1
  grep -qE "^test result" "$log" && break
  grep -qE "repo install failed|Cargo artifact build failed: .*repo/|NOT RUN|capacity|exceeds its source boundary|ended with exit code 7[56]" "$log" || break
  sleep 300
done
