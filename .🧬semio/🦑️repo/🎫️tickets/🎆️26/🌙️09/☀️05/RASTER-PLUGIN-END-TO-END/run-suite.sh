#!/usr/bin/env bash
set -uf
cd /Users/ueli/Documents/semio
export CARGO_INCREMENTAL=0 SEMIO_HOST_CAPACITY_DIRECTORY=/Users/ueli/Library/Caches/semio/host-capacity
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
G="$T/🗑️generated"
suite="$1"; manifest="$2"
args=()
while read -r key name; do [ "$key" = "$suite" ] && { [ -n "${EXCLUDE:-}" ] && [[ "$name" =~ $EXCLUDE ]] && continue; args+=(-p "$name"); }; done < /private/tmp/claude-501/s/428942621170/scratchpad/pkgs.txt
SEMIO_HOST_CAPACITY=off repo cargo --store=shared --configuration=prototype -- test --jobs 1 --no-fail-fast --manifest-path "$manifest" "${args[@]}" ${EXTRA:-} > "$G/suite-$3.txt" 2>&1
grep -nE "^error|^test .*FAILED|test result: FAILED|panicked" -A3 "$G/suite-$3.txt" | cut -c1-400 | head -60
echo "ok-results: $(grep -c 'test result: ok' "$G/suite-$3.txt")"
