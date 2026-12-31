#!/bin/sh
# usage: m17-sent.sh <name> <workspace folder> <crates> <lib|tests> <digest> ; g1-m17: one check whose source is already in the store (sent by worker-check.sh while the mark was on), through first-free.py, from the memory that script asks for; at most three tries after a refusal for memory. A digest is required: without it the mark would stay lifted while the source is sent.
C="$(cd "$(dirname "$0")" && pwd)"; F="$C/../RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/first-free.py"; L="$HOME/.local/share/semio/rce-logs/20261231"; cd "${C%/.🧬semio/*}" || exit 9
[ ${#5} = 64 ] || { echo "no digest"; exit 9; }
i=1; while :; do echo "$(date +%T) $1 waits for g1-m17, try $i"; python3 -I "$F" 60 "$L/$1.log" -- sh "$C/worker-check.sh" "$1" "$2" "$3" "$4" @MACHINE@ "$5"; r=$?; echo "$(date +%T) $1 EXIT $r"; case $r in 2|3) [ $i -lt 3 ] || exit $r; i=$((i+1));; *) exit $r;; esac; done
