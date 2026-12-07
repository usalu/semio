#!/bin/sh
H=$(cd "$(dirname "$0")" && pwd)
printf 'root %s/root\nsucc %s/succ root\n' "$H" "$H" > "$H/queue.txt"
PRECHECK_ROOT="$H/live/" PRECHECK_TTL=0 python3 "$H/../conflicts.py" "$H/queue.txt" 10 > "$H/actual.txt"
rm -f "$H/queue.txt"
if diff "$H/expected.txt" "$H/actual.txt"; then echo PASS; rm -f "$H/actual.txt"; else echo FAIL; exit 1; fi
