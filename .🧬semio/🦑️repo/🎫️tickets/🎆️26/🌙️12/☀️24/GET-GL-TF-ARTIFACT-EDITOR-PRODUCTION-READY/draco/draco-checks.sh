#!/bin/zsh
# 🧪️ All heavy twin checks one after another under one capacity grant:
# repo capacity run --memory=1024 -- zsh <path>
here=${0:A:h}
for step in "draco-stress.ts" "draco-fuzz.ts 1" "draco-fuzz.ts 7" "draco-fuzz.ts 4242" "draco-measure.ts 224" "draco-measure.ts 316"; do
  print "== $(date +%T) $step"
  /usr/bin/time -l repo "$here/${step%% *}" ${=step#${step%% *}} 2>&1 | grep -v '^ .*  [a-z]' | grep -v '^ *[0-9]*  [a-z ]*$' | tail -14 | cut -c1-600
  print "exit ${pipestatus[1]}"
done
