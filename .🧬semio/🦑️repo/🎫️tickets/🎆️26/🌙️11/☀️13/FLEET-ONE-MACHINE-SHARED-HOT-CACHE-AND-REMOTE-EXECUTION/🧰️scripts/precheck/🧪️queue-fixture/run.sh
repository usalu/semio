#!/bin/sh
H=$(cd "$(dirname "$0")" && pwd)
python3 "$H/gen.py"
printf 'A %s/A\nB %s/B\nC %s/C\n' "$H" "$H" "$H" > "$H/queue.txt"
PRECHECK_ROOT="$H/live/" PRECHECK_TTL=0 python3 "$H/../conflicts.py" "$H/queue.txt" 10 > "$H/actual.txt"
python3 "$H/oracle.py" A B C > "$H/oracle.txt"
PRECHECK_ROOT="$H/live/" python3 "$H/../conflicts.py" "$H/queue.txt" --tip C --out "$H/tip" >/dev/null
for m in "up:" "before:--before"; do
PRECHECK_ROOT="$H/live/" python3 "$H/../conflicts.py" "$H/queue.txt" --proof-stage C ${m#*:} --out "$H/proof-${m%%:*}" >/dev/null
done
PRECHECK_ROOT="$H/live/" python3 "$H/../conflicts.py" "$H/queue.txt" --proof-stage C --for d/clean/t.ts --out "$H/proof-for" >/dev/null
rm -f "$H/queue.txt"
st=0
python3 "$H/proof.py" || st=1
python3 "$H/tip.py" || st=1
diff "$H/expected.txt" "$H/actual.txt" || st=1
diff "$H/oracle.txt" "$H/actual.txt" || st=1
if [ $st = 0 ]; then echo PASS; rm -rf "$H/actual.txt" "$H/oracle.txt" "$H/tip" "$H/proof-up" "$H/proof-before" "$H/proof-for"; else echo FAIL; fi
exit $st
