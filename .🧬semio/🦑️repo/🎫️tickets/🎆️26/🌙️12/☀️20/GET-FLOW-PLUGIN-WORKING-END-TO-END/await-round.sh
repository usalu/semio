#!/bin/sh
# ⏳️ Waits at most nine and a half minutes for a describe round to finish, fail or run out of compiler image space, then shows where it is: await-round.sh <round log>
here=$(cd "$(dirname "$0")" && pwd -P); L="$here/🗑️generated/site/site-describe.log"; n=$(grep -c "group done" "$1")
stuck(){ tail -1 "$L" | grep -aE "waiting ([1-9][0-9]{2,}) s for compiler image space"; }
i=0; while [ $i -lt 57 ]; do [ "$(grep -c 'group done' "$1")" = "$n" ] || break; grep -qE "^FAIL|round exit" "$1" && break; stuck && break; sleep 10; i=$((i+1)); done
date '+%H:%M:%S'; tail -2 "$1" | cut -c1-200; grep -aE "^\[native-build\] [0-9]+ unit" "$L" | tail -1 | cut -c1-210; tail -1 "$L" | cut -c1-240
