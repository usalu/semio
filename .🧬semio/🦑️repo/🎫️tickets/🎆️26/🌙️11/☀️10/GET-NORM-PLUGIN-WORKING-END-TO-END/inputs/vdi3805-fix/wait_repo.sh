#!/bin/bash
cd /Users/ueli/Documents/semio
for i in $(seq 1 200); do
  out=$(timeout 90 repo fleet status 2>&1); rc=$?
  if [ $rc = 0 ] && ! echo "$out" | grep -q "front door did not start"; then echo UP > "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated/vdi3805-fix/repo_up.txt"; exit 0; fi
  sleep 120
done
