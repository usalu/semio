#!/bin/zsh
# Re-flies flight 89 while the failure is the exit-75 promotion refusal (the live tree churns during promotion).
T="$1"; G="$T/🗑️generated/fly"
for n in 1 2 3 4 5 6; do
  zsh "$T/flight-retry.sh" "$G/flight89j$n" flight-89; rc=$?
  echo "LOOP $n rc=$rc $(date +%H:%M:%S)" >> "$G/flight89j.loop"
  [ $rc -eq 0 ] && exit 0; grep -q "needs an implementation sealed" "$G/flight89j$n-r1.txt" || exit $rc
  sleep 20
done
exit 75
