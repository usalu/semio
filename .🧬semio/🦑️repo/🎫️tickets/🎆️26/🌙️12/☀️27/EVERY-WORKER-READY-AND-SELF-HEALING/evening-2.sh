#!/bin/zsh
# The steps of evening-steps.txt from 18:00 on, one at a time in the hub queue, so that this ticket never holds more than one place. Edit the list at any time; a line starting with # is skipped; the file EVENING-STOP ends it before the next step. It gives way: no step starts while `quiet` stands, or while another session holds or waits for a place with a command that names norm.
T="${0:A:h}"; H="$T/../../☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py"; cd "$T" || exit 2; typeset -A done_
[ "$1" = now ] || while [ "$(date +%m%d%H%M)" -lt 12291800 ]; do sleep 60; done
while :; do
  [ -f EVENING-STOP ] && { echo "$(date +%T) stopped"; exit; }
  next=""; while IFS= read -r l; do [[ -z "$l" || "$l" = \#* || -n "${done_[$l]}" ]] || { next="$l"; break; }; done < evening-steps.txt
  [ -z "$next" ] && { echo "$(date +%T) all steps done"; exit; }
  while [ -e ~/.local/share/semio/hub-slots/quiet ] || python3 -I norm-runs.py; do [ -f EVENING-STOP ] && break; sleep 30; done
  [ -f EVENING-STOP ] && continue
  done_[$next]=1; w=(${=next}); n="🗑️generated/evening-${w[2]%.sh}.log"; echo "$(date +%T) queued $next"
  python3 -I "$H" worker-readiness timeout --signal=TERM 2640 "${w[1]}" "$T/${w[2]}" > "$n" 2>&1; echo "$(date +%T) $next exit $? $(grep -E 'exit [0-9]+' "$n" | tail -1 | cut -c1-120)"
done
