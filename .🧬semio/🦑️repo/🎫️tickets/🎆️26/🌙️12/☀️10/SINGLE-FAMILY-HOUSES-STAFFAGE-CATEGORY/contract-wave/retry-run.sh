#!/bin/bash
# usage: retry-run.sh <case-ts> <log>; reruns while the failure is ENOSPC of the shared test-output volume
cd /Users/ueli/Documents/semio
for i in 1 2 3 4 5 6; do
  SEMIO_HOST_CAPACITY=off repo test-file "$1" > "$2" 2>&1
  grep -q "ENOSPC" "$2" || break
  sleep 60
done
