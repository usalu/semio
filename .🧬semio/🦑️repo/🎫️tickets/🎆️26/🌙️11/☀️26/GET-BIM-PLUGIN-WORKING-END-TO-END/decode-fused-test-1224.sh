#!/bin/sh
# The decode-fused laws: applies the patch to the live tree if it is not there, then runs the record decoder tests.
# Run from the repository root after build round 5, on a quiet machine. Passing lets the patch into the next build.
set -e
cd "$(dirname "$0")"; ticket=$(pwd)
cd ../../../../../../..
patch="$ticket/decode-fused-1223.patch"
if patch -p1 --binary -E -F0 --dry-run -f -i "$patch" >/dev/null 2>&1; then patch -p1 --binary -E -F0 -i "$patch"; fi
exec repo cargo --store=shared --configuration=release --parallelism=2 -- test -p semio-framework-value-native-owned --test native_fields
