#!/bin/zsh
# usage: take-slot.sh <wave-dir>  prints the slot taken (blocks until one is free or stale)
W=$1
for i in $(seq 1 200); do
  now=$(date +%s)
  for s in 1 2 3 4; do
    d="$W/proof-slots/slot-$s"
    if [ -d "$d" ]; then
      t=$(sed -n 2p "$d/owner" 2>/dev/null); [ -z "$t" ] && t=$now
      if [ $((now-t)) -gt 1800 ]; then rm -r "$d" 2>/dev/null; fi
    fi
    if mkdir "$d" 2>/dev/null; then printf 'H222\n%s\n' "$(date +%s)" > "$d/owner"; echo "slot-$s"; exit 0; fi
  done
  sleep 20
done
exit 1
