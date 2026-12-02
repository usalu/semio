#!/bin/bash
B=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
OUT="$1"; shift
mkdir -p "$OUT" "$OUT/art"
i=0
for f in "$@"; do i=$((i+1)); SEMIO_TEST_ARTIFACT_DIR="$OUT/art" timeout 600 "$B" test "$f" > "$OUT/$i.log" 2>&1; echo "$i $? $f" >> "$OUT/index.txt"; done
