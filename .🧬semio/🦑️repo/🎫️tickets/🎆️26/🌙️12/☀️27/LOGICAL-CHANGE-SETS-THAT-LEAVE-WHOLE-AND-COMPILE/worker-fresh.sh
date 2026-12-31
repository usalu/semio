#!/bin/sh
# usage: worker-fresh.sh <name> <worker> <lib|tests> <workspace folder> <crates> [--stage=<name>] ; the command start-when-free.py starts on a worker without a mark: compares <name>-folder with live (and the stage) and lays it anew when one byte differs, then type-checks it there with one compile job (worker-check.sh). Refuses a folder without the two files that mark the repository's root.
C="$(cd "$(dirname "$0")" && pwd)"; G="$C/🗑️generated"; H="$HOME/.local/share/semio"; cd "${C%/.🧬semio/*}" || exit 9
n="$1"; w="$2"; k="$3"; d="$4"; p="$5"; s="$6"; t=; [ "$k" = tests ] && t=--tests; F="$H/$n-folder"
state="$(python3 -I "$C/folder-proof.py" "$F" $s 2>/dev/null | head -1)"; echo "$(date +%T) $n: $state"
case "$state" in "0 files"*) state=old;; *"others: []") [ -z "$s" ] && ! echo "$state" | grep -q ', 0 differ' && state=old;; *) state=old;; esac
if [ "$state" = old ]; then [ -d "$F" ] && mv "$F" "$F-old-$(date +%H%M%S)"; nice -n 19 python3 -I "$C/crate-folder.py" "$d" "$p" "$F" $s $t > "$G/folder-$n.log" 2>&1 || { echo "$(date +%T) $n: folder refused"; tail -3 "$G/folder-$n.log"; exit 6; }; echo "$(date +%T) $n: laid anew"; fi
[ -f "$F/📋️build-owners.json" ] && [ -f "$F/📋️project.json" ] || { echo "$n: no root files"; exit 6; }
exec sh "$C/worker-check.sh" "$n" "$d" "$p" "$k" "$w"
