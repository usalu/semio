#!/bin/zsh
# usage: cargo-retry.sh <package> <log>; retries while the installed repo does not match the checkout contract
cd /Users/ueli/Documents/semio || exit 2
for attempt in 1 2 3 4 5 6 7 8 9 10 11 12; do
  SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p "$1" > "$2" 2>&1
  rc=$?
  if ! grep -q "does not match the checkout's contract" "$2"; then echo "attempt=$attempt rc=$rc" >> "$2"; exit $rc; fi
  sleep 150
done
echo "gave up: contract mismatch persisted" >> "$2"; exit 3
