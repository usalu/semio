#!/bin/sh
# usage: gate-4.sh <absolute checkout root> ; the four tests of set-gate-3 that the light copy refuses, one step of the hub's slot; real exit code in the last line of gate-4.log.
cd "$1" || exit 9; G="$(dirname "$0")/🗑️generated"; set --; while IFS= read -r f || [ -n "$f" ]; do set -- "$@" "$f"; done < "$G/gate-4.txt"
repo --language=en stage test "$HOME/.local/share/semio/set-gate-3-stage" -- "$@" > "$G/gate-4.log" 2>&1; r=$?; echo "EXIT $r" >> "$G/gate-4.log"; exit $r
