#!/bin/bash
# usage: ex-D-run.sh <workspace-dir> <log> <cargo test args...>; retries on SIGTERM and disk-pressure failures
dir="$1"; log="$2"; shift 2
cd "$dir" || exit 2
for n in $(seq 1 15); do
  while [ "$(df -k /System/Volumes/Data | awk 'NR==2{print $4}')" -lt 3000000 ]; do sleep 20; done
  env CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= nice -n 10 cargo test -j2 "$@" > "$log" 2>&1
  rc=$?
  echo "ATTEMPT $n EXIT $rc" >> "$log.status"
  [ $rc -eq 0 ] && break
  if [ $rc -eq 143 ] || [ $rc -eq 137 ] || grep -qE "Input/output error|No space left|extern location|unexpectedly panicked|could not write output" "$log"; then sleep 20; continue; fi
  break
done
echo "DONE $rc" >> "$log.status"
