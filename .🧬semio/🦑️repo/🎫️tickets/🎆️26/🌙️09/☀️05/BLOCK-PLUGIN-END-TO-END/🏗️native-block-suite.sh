#!/usr/bin/env bash
# usage: native-block-suite.sh <workspace under the frozen copy>:<package>[:<cargo features>] ...
# 🧪️ Tests each package on its own from the frozen copy, removes its test binaries and reports counts, failures and overflows.
here=$(cd "$(dirname "$0")" && pwd); S=/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane
for row in "$@"; do
 IFS=: read -r w p features <<< "$row"
 "$here/🏗️native-block-check.sh" "test-$p" "$w" test -p "$p" ${features:+--features "$features"} --lib --no-fail-fast | head -1
 L="$here/🗑️generated/native-test-$p.log"
 grep -aE '^test .*(FAILED|every_saved_document|switching_the_example|brush_preview_publications|picked_brep)|^test result|overflowed its stack|^error(\[|:)' "$L" | grep -vE '^error: (test failed|[0-9])' | cut -c1-200 | head -40
 find "$S/b/debug/build/$p" -type f -perm -u+x -delete 2>/dev/null
 free=$(df -g / | awk 'NR==2{print $4}'); echo "free ${free} GiB"; [ "$free" -lt 9 ] && { echo "STOP: disk"; break; }
done
