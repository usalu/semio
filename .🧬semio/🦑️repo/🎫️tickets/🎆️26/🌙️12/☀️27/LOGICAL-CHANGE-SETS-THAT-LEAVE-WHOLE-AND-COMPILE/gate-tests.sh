#!/bin/sh
# usage: gate-tests.sh ; all test files of set-gate-3 (gate-files.txt) as ONE step of the hub's slot; the real exit code stands in the last line of gate-tests.log.
cd "${0%/.🧬semio/*}" || exit 9; C=$(dirname "$0"); set --; while IFS= read -r f || [ -n "$f" ]; do set -- "$@" "$f"; done < "$C/🗑️generated/gate-files.txt"
repo --language=en stage test "$HOME/.local/share/semio/set-gate-3-stage" -- "$@" > "$C/🗑️generated/gate-tests.log" 2>&1; r=$?; echo "EXIT $r" >> "$C/🗑️generated/gate-tests.log"; exit $r
