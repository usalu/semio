#!/bin/sh
# 🔭️ Prints where the native run and the release component build stand. Usage (repo root): sh <this file>
export LC_ALL=en_US.UTF-8; G="$(cd "$(dirname "$0")" && pwd)/🗑️generated"; L="$G/site-component-release.log"; f=$(ls -t "$G"/native/*.log | head -1)
date; ls -lT "$f" "$L" | awk '{print $5,$8}'; basename "$f"; grep -acE 'Compiling|Checking' "$f"
grep -aE '^error|could not compile|^test result|^    Finished' "$f" | sort | uniq -c | cut -c1-260 | head -12
grep -aoE '(Compiling|Checking) semio-[^ ]*' "$f" | tail -2; tail -1 "$f" | cut -c1-220
tr '\r' '\n' < "$L" | grep -a '^\[native-build\]' | tail -2 | cut -c1-260
tr '\r' '\n' < "$L" | grep -aE ': error(\[|:)|component build exit|running the build again' | tail -4 | cut -c1-250
tr '\r' '\n' < "$L" | grep -aoE 'unit semio_[a-z0-9_]+' | tail -1
