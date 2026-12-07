#!/bin/zsh
cd "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H403" || exit 1
G=../../🗑️generated/RS82
IDS=$(cat $G/ids.txt)
for i in 1 2 3 4 5 6; do
  python3 ../RS82-restage.py ${=IDS} > $G/run.txt 2>&1
  n=0
  for c in $G/res/*/*.conflict(N); do
    [ -e ${c%.conflict} ] && continue
    python3 ../RS82-tok.py $c >/dev/null 2>&1 && n=$((n+1))
  done
  [ $n = 0 ] && break
done
/usr/bin/grep -v "^  merged" $G/run.txt | cut -c1-260
