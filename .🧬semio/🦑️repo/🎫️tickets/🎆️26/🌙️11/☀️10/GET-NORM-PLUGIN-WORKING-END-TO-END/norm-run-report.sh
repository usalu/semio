#!/bin/sh
# 📊️ norm-run-report.sh <log>: counts and causes of one finished norm run.
f=$1; y=$(mktemp); tr '\r' '\n' < "$f" > "$y"; export LC_ALL=C
echo "== $(basename "$f"): compiled $(grep -acE '^ +Compiling' "$y"), $(grep -aoE 'ended with exit code [0-9]+' "$y" | tail -1)"
awk '/^running [0-9]+ test/{n+=$2}/^test .* ok$/{p++}/^test .* FAILED$/{f++}/^test .* \.\.\. ignored/{i++}END{print "counted",n+0,"pass",p+0,"fail",f+0,"ignored",i+0; r=n-p-f-i; if(r!=0) print "WARNING",r,"announced tests without a verdict line of their own (merged output or a crash)"}' "$y"
grep -aE '^test .*FAILED$' "$y" | cut -c1-200
grep -aE -A6 '^error(\[|: could not)' "$y" | cut -c1-240 | head -40
grep -aE 'NOT RUN' "$y" | cut -c1-240 | head
grep -aE -A2 "^thread '.*panicked" "$y" | grep -avE '^--|^note|^$' | cut -c1-260 | head -70
rm -f "$y"
