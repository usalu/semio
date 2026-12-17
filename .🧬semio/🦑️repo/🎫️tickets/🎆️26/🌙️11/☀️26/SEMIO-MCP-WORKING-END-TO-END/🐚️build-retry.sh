#!/bin/sh
# usage: build-retry.sh TARGET LOGPREFIX [repo run flags…] ; retries after 5 min on exit 75 (peer half-landed edit), a contract/native-start refusal, a capacity tempfail, a stall or an outside SIGTERM, max 8 tries
t=$1; p=$2; shift 2; n=0
while :; do
  n=$((n+1)); repo run "$t" "$@" > "🗑️generated/$p-$n.txt" 2>&1; c=$?
  echo "EXIT $c" >> "🗑️generated/$p-$n.txt"
  refused=0
  grep -q -e "does not match the checkout's contract" -e "Repository Cargo cannot start natively" -e "HostCapacityRefused" -e "Internal error:" -e "image graph (.cache/b/g) is full" -e "ran out of space in image" -e "LaneGrowthRefusedV1" -e "NativeBuildReserveShortfallV1" -e "is still not there although the replica has settled" -e "admission-tempfail" -e "project graph could not be read" -e "Failed to process project graph" -e "slice worker" -e "graph service could not answer" -e "graph service made no progress" -e "no progress for 40 min" -e "SIGTERM received" -e "could not be created for" "🗑️generated/$p-$n.txt" && refused=1
  { [ $c -eq 75 ] || [ $refused -eq 1 ]; } && [ $n -lt 8 ] && { sleep 300; continue; }
  echo "$p-$n" > "🗑️generated/$p-last.txt"; exit $c
done
