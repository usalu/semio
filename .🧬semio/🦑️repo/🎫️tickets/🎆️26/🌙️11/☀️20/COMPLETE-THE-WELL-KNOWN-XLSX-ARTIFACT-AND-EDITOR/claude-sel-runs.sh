#!/bin/zsh
T=${0:A:h}; BUN=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
cd $T; L=$T/🗑️generated/sel; mkdir -p $L; : > $L/summary.txt
for round in 1 2; do for suite in clipboard history; do for loc in en de; do
  while pgrep -f "e2e-" >/dev/null; do sleep 20; done
  repo capacity run --memory=1536 --lang=en -- $BUN $T/e2e-$suite.ts $loc > $L/$suite-$loc-$round.log 2>&1; c=$?
  print "$suite $loc round$round exit=$c $(grep RESULT $L/$suite-$loc-$round.log)" >> $L/summary.txt
done; done; done
echo finished >> $L/summary.txt
