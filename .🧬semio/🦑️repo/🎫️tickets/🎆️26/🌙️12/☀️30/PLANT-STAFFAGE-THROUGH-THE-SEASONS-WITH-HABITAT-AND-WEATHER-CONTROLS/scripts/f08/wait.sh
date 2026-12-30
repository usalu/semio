#!/bin/bash
# ⏳️ wait.sh <asset…>: returns when the proof findings of one of the plants are newer than its season file, or after 170 s; prints which are ready.
T="$(cd "$(dirname "$0")/../.." && pwd)"; S=/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation
ready() { for a in "$@"; do [ "$T/🗑️generated/proof/$a.txt" -nt "$S/$a/🍂️season/🔣️.json" ] && echo "ready $a"; done; }
for i in $(seq 1 34); do [ -n "$(ready "$@")" ] && break; sleep 5; done
ready "$@"; date +%T
