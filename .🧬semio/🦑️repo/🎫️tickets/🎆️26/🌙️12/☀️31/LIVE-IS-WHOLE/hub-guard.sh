#!/bin/sh
# 🛡️ Night guard of the hub's list, on the coordinating session's word of 31 December, 21:28: when the four old norm lines stand on live, hub-rest.py puts the good list and lock back, only if the own texts of g1-m02, g1-m08 and g1-m20 are exactly the sums allowed; at most twice until 1 January, 07:00, counted in 🗑️generated/hub-guard-count.txt. Ends after each case, so that somebody looks at g1-m20. Usage, from the checkout root: sh hub-guard.sh
D="$(dirname "$0")"; N="$D/🗑️generated/hub-guard-count.txt"; [ -f "$N" ] || echo 0 > "$N"
while [ "$(date +%y%m%d%H%M)" -lt 2701010700 ]; do
  if grep -qE '📗️eurocode/🗃️apps/(🌍️en1997|🫨️en1998)' 🌎️hub/Cargo.toml; then
    n=$(cat "$N"); echo "$(date +%T) the old lines are on live ($(shasum -a 256 🌎️hub/Cargo.toml | cut -c1-8)), case $((n+1))"
    [ "$n" -ge 2 ] && { echo "twice already, the hub stays closed until the morning"; exit 2; }
    python3 -I "$D/hub-rest.py"; r=$?; grep -qE '📗️eurocode/🗃️apps/(🌍️en1997|🫨️en1998)' 🌎️hub/Cargo.toml || echo $((n+1)) > "$N"; echo "$(date +%T) ended $r"; exit $r
  fi; sleep 30; done; echo "$(date +%T) morning, the guard ends"
