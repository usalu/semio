#!/bin/zsh
# Every half hour: are the unsent files of m08, m22 and m02 still in their folders? Two small calls each; ends at once when more than ten are gone. Not while `quiet-g1-<machine>` is set.
T="${0:A:h}"; Q="$HOME/.local/share/semio/hub-slots"; n=0
while :; do n=$((n+1))
  for m in m08 m22 m02; do
    [ -f "$Q/quiet-g1-$m" ] && { echo "$(date +%T) $m quiet"; continue; }
    timeout 150 python3 -I "$T/silent-sample.py" $m 500 $n > "$T/🗑️generated/silent-$m.txt" 2>&1; c=$?; head -1 "$T/🗑️generated/silent-$m.txt" | cut -c1-420; tail -1 "$T/🗑️generated/silent-$m.txt" | cut -c1-200
    if [ $c = 1 ] && grep -q "GONE" "$T/🗑️generated/silent-$m.txt"; then echo "EVENT files are leaving on $m"; cut -c1-900 "$T/🗑️generated/silent-$m.txt"; exit 1; fi
  done
  sleep 1500
done
