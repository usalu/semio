#!/bin/sh
# 🧪️ One urgent native test of a source tree in the shared build queue: check.sh <log name> <source tree> <package> [filter]
cd /Users/ueli/Documents/semio || exit 1
T="$(dirname "$(cd "$(dirname "$0")" && pwd)")"; C="$PWD/.cache/native-mcp"; L="$T/🗑️generated/runtime/checks/$1.log"
NATIVE_FIRST=1 NATIVE_NEXT=0 NATIVE_MEMORY=2600 NATIVE_SOURCE="$2" sh "$T/native-cargo.sh" test --offline --no-fail-fast --manifest-path Cargo.toml -p "$3" --target-dir "$C/t/night" --config "build.build-dir=\"$C/b/night\"" ${4:+-- "$4"} > "$L" 2>&1
echo "$1: exit $?"; grep -E "^test result|^test .*FAILED|left:|right:|could not compile" "$L" | cut -c1-200 | head -30
