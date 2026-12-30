#!/bin/bash
# 🚦️ Before a browser starts: refuses (exit 3) only when memory pressure stays above normal for more than a minute.
for attempt in 1 2 3 4 5 6 7; do
  [ "$(sysctl -n kern.memorystatus_vm_pressure_level)" -eq 1 ] && exit 0
  [ "$attempt" -lt 7 ] && sleep 10
done
echo "GATE: memory pressure $(sysctl -n kern.memorystatus_vm_pressure_level) for over a minute"
exit 3
