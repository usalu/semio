#!/bin/zsh
# 🛡️ Holds the host-capacity warden in observe while foreign pressure (fseventsd) dominates, and flips it back to enforce for good when disk free < 12 GiB or kernel pressure is critical. usage: warden-guard.sh
W=$HOME/Library/Caches/semio/host-capacity/warden
echo observe > $W/mode.tmp && mv $W/mode.tmp $W/mode
while true; do
  free=$(df -g / | awk 'NR==2{print $4}')
  lvl=$(sysctl -n kern.memorystatus_vm_pressure_level 2>/dev/null)
  if (( free < 12 )) || [[ $lvl == 4 ]]; then echo enforce > $W/mode.tmp && mv $W/mode.tmp $W/mode; echo "$(date +%H:%M:%S) enforce restored free=$free level=$lvl"; exit 0; fi
  [[ $(cat $W/mode) == enforce ]] && { echo "$(date +%H:%M:%S) enforce set by someone else, guard exits"; exit 0; }
  sleep 15
done
