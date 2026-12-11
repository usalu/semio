#!/bin/zsh
G=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/cj
cd /Users/ueli/Documents/semio
deadline=$(( $(date +%s) + 7200 ))
for package in semio-framework-capacity-run-request semio-plugin-tests-05-4; do
  while :; do
    SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --no-fail-fast -p $package > $G/retry-$package.log 2>&1
    code=$?
    if [ $code -eq 0 ]; then echo "$package PASS" >> $G/retry-status.log; break; fi
    if grep -q "does not match the checkout\|cannot open a lane\|NOT RUN\|retry later\|host volume has" $G/retry-$package.log && [ $(date +%s) -lt $deadline ]; then
      echo "$package refused $(date +%H:%M), retry in 180 s" >> $G/retry-status.log; sleep 180; continue
    fi
    echo "$package EXIT $code" >> $G/retry-status.log; break
  done
done
echo "LOOPDONE" >> $G/retry-status.log
