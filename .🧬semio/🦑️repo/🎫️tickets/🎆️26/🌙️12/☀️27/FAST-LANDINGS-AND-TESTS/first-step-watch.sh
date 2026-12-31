#!/bin/zsh
# 📮 first-step-watch.sh [minutes]: asks every ten minutes which machines have all files of first-step-files.txt, g1-m03 (held up by its disk) only every sixth time (who-has.py of worker-readiness, read-only, records first); ends when all but g1-m03 have them. Prints a row whenever the answer changes.
[ -n "$ZSH_VERSION" ] || exec /bin/zsh "$0" "$@"
T=${0:A:h}; cd /Users/ueli/Documents/semio || exit 9; paths=(${(f)"$(<$T/first-step-files.txt)"}); end=$(( $(date +%s) + 60 * ${1:-110} )); last=
n=0
while [ $(date +%s) -lt $end ]; do
 who=m02,m06,m07,m08,m10,m11,m14,m15,m16,m17,m18,m20,m21,m22; [ $((n % 6)) = 5 ] && who=$who,m03; n=$((n+1))
 out=$(nice -n 10 python3 -I $T/../EVERY-WORKER-READY-AND-SELF-HEALING/who-has.py --ask --only $who $paths 2>&1); r=$?
 if [ "$out" != "$last" ]; then echo "== $(date +%T) exit $r"; print -r -- "$out" | cut -c1-330; last=$out; fi
 print -r -- "$out" | grep -E '^NOT' | grep -qv ' m03 ' || { echo "ALL BUT g1-m03 HAVE THEM $(date +%T)"; exit 0; }
 sleep 600
done; echo "time is up $(date +%T)"; exit 1
