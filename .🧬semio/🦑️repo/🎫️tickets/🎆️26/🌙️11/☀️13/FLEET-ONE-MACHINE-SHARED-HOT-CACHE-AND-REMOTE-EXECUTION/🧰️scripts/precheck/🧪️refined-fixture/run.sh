#!/bin/sh
H=$(cd "$(dirname "$0")" && pwd)
python3 "$H/gen.py"
printf 'P %s/P\nQ %s/Q\n' "$H" "$H" > "$H/q1.txt"
printf 'P %s/P\nW %s/W\nQ %s/Q\n' "$H" "$H" "$H" > "$H/q2.txt"
for q in q1 q2; do PRECHECK_ROOT="$H/live/" PRECHECK_TTL=0 python3 "$H/../conflicts.py" "$H/$q.txt" 10 > "$H/$q.actual"; done
rm -f "$H/q1.txt" "$H/q2.txt"
st=0
diff "$H/q1.expected" "$H/q1.actual" || st=1
diff "$H/q2.expected" "$H/q2.actual" || st=1
if [ $st = 0 ]; then echo PASS; rm -f "$H"/*.actual; else echo FAIL; fi
exit $st
