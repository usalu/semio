#!/bin/sh
# ⏳️ Waits until one of the named stage logs ends, at most nine and a half minutes, and prints each one's state: await-stage.sh <name>...
L="$(cd "$(dirname "$0")" && pwd -P)/🗑️generated/site"; i=0
while [ $i -lt 114 ]; do for n in "$@"; do case "$(tail -1 "$L/$n.log" 2>/dev/null)" in EXIT*) i=999;; esac; done; [ $i = 999 ] || sleep 5; i=$((i+1)); done
date '+%H:%M:%S'; for n in "$@"; do echo "$n $(grep -aEc '^ *Compiling' "$L/$n.log" 2>/dev/null) crates | $(tail -1 "$L/$n.log" 2>/dev/null | cut -c1-200)"; done
