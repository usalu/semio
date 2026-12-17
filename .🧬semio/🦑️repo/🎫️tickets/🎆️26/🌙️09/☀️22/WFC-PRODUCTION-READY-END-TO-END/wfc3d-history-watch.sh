#!/bin/sh
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/🗑️generated"
last=0; saved="$G/w4.last-tail"
while [ ! -f "$G/w4.rc" ]; do
  s=$(wc -c < "$G/w4.err" 2>/dev/null || echo 0)
  if [ "$s" -lt "$last" ] && [ -s "$saved" ]; then { echo "=== attempt ended before $(date) (size $last) ==="; cat "$saved"; } >> "$G/w4.history"; fi
  [ "$s" -gt 0 ] && tail -n 40 "$G/w4.err" > "$saved"
  last=$s; sleep 5
done
{ echo "=== final $(date) $(cat "$G/w4.rc") ==="; tail -n 40 "$G/w4.err"; } >> "$G/w4.history"
