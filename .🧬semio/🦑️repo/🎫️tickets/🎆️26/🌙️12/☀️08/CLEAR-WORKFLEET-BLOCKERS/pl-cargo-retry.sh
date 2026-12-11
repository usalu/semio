#!/bin/sh
# usage: pl-cargo-retry.sh <log> <cargo args...>; retries while the repo reinstall or a full disk refuses the call
log="$1"; shift
cd /Users/ueli/Documents/semio || exit 2
n=0
while [ "$n" -lt 40 ]; do
  n=$((n+1))
  SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- "$@" > "$log" 2>&1
  code=$?
  if grep -q "does not match the checkout\|No space left\|cannot start natively" "$log"; then sleep 45; continue; fi
  echo "exit $code (attempt $n)" >> "$log"
  exit $code
done
echo "gave up" >> "$log"
