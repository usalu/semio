#!/bin/zsh
T=${0:A:h}; BUN=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
cd $T; L=$T/🗑️generated/sel; : > $L/loop.txt
for i in 1 2 3 4 5 6; do
  while pgrep -f "e2e-" >/dev/null; do sleep 20; done
  repo capacity run --memory=1536 --lang=en -- $BUN $T/e2e-history.ts de > $L/hist-de-fix$i.log 2>&1; c=$?
  print "fix$i exit=$c $(grep RESULT $L/hist-de-fix$i.log)" >> $L/loop.txt
  [ $c != 0 ] && break
done
echo finished >> $L/loop.txt
