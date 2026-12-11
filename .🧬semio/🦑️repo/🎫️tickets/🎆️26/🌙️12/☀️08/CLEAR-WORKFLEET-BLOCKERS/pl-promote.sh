#!/bin/sh
cd /Users/ueli/Documents/semio || exit 2
n=0
while [ "$n" -lt 6 ]; do
  n=$((n+1))
  SEMIO_LANGUAGE=en SEMIO_REPO_SEAL=promote repo fleet status > "$1.$n" 2>&1
  code=$?
  echo "attempt $n exit $code" >> "$1"
  if grep -qi "receipt-missing\|load-timeout\|trees-incoherent" "$1.$n"; then sleep 60; continue; fi
  exit $code
done
