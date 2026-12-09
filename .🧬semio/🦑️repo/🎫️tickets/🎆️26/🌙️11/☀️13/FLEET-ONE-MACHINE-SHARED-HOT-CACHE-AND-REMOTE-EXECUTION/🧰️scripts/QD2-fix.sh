#!/bin/zsh
# usage: QD2-fix.sh : tok-merge and install every conflict in m/ ; reports unresolved
cd "$(dirname "$0")/H403"
for c in ../../🗑️generated/QD2/m/*.conflict; do
  t=${c%.conflict}; tag=$(basename $t)
  [ -f $t ] && continue
  if python3 ../QD2-tok.py $c >/dev/null 2>&1; then python3 ../QD2-inst.py $tag; else echo "UNRESOLVED $tag: $(sed -n 1p ${t}.path 2>/dev/null)"; fi
done
