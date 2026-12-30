#!/bin/zsh
T=${0:A:h}; D=${T:h:h}; export SEMIO_REPO_SELF_REINSTALL=off
while ps -axo command | grep -v grep | grep -q "stage cargo .*/paint-press-both-CHECK-stage "; do sleep 20; done
free=$(df -g /Users | awk 'NR==2{print $4}')
if (( free < 30 )); then echo "not started: $free GiB free on /Users"; exit 9; fi
echo "the check ended, $free GiB free, $(date +%T): joining the line"
cd /Users/ueli/Documents/semio && exec python3 -I "$D/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py" change-sets zsh "$T/seal-step.sh" "$@"
