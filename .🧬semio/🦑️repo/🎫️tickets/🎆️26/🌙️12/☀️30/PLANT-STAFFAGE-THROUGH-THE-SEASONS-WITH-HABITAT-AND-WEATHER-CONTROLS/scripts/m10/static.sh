#!/bin/bash
# 🧾️ Static season check of the plants given, one after the other, into 🗑️generated/m10/static-<asset>.txt.
d="$(dirname "$0")"; g="$d/../../🗑️generated/m10"
for a in "$@"; do for try in 1 2 3 4; do "$d/run.sh" check "$a" --static > "$g/static-$a.txt" 2>&1; code=$?; [ $code -ne 143 ] && break; done; echo "$a exit $code" >> "$g/static-$a.txt"; done
