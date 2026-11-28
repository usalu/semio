#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated
for i in 1 2 3 4 5 6; do
  repo capacity run --memory=4096 --cpu=2 -- $T/view-fix-run3.sh > $G/view-fix3-cap.txt 2>&1
  if grep -q "could not compile" $G/view-fix3-laws.txt; then echo "attempt $i compile-broken" >> $G/view-fix3-attempts.txt; sleep 240; else echo "attempt $i ran" >> $G/view-fix3-attempts.txt; break; fi
done
echo finished >> $G/view-fix3-attempts.txt
