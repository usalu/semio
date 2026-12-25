#!/bin/sh
# ⏳️ Waits at most nine and a half minutes for news of a driver stage: its end, a compiler error, or another linked, described or staged component: await-driver.sh <stage>
here=$(cd "$(dirname "$0")" && pwd -P); L="$here/🗑️generated/site/$1.log"; E="$here/🗑️generated/site/driver-errors.txt"
news(){ tail -1 "$L" | grep -a '^EXIT'; grep -aE "component\(s\) linked|^\[describe\]|^round|failure\(s\) in" "$L" | tail -1 | cut -c1-200; grep -aoE "[0-9]+/[0-9]+ component\(s\) staged" "$L" | tail -1; grep -E "^error\[E" "$E" 2>/dev/null | sort -u; }
before=$(news); i=0; while [ $i -lt 56 ]; do [ "$(news)" = "$before" ] || break; sleep 10; i=$((i+1)); done
date '+%H:%M:%S'; news; grep -aE "^\[native-build\] [0-9]+ unit" "$L" | tail -1 | cut -c1-200
