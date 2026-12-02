#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated
cd /Users/ueli/Documents/semio
for i in 1 2 3 4; do
  repo capacity run --memory=4096 --cpu=2 -- $T/regen-descriptors.sh process demonstrator > $G/us-g8.txt 2>&1; rc=$?
  grep -q "wait-cancelled" $G/us-g8.txt || break
done
echo "exit=$rc" >> $G/us-g8.txt
