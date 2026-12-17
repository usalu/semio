#!/bin/sh
# Retries the doctor's grow pass (`repo doctor --grow`) until the rust image was stretched: a macOS image can only be stretched while no build holds it, so a quiet moment between builds is taken as soon as it comes. Output goes to the generated folder of the ticket; stops after 3 h.
T=$(cd "$(dirname "$0")" && pwd)
log="$T/🗑️generated/grow-rust-image-when-quiet.log"
end=$(( $(date +%s) + 10800 ))
while [ "$(date +%s)" -lt "$end" ]; do
  out=$(repo doctor --grow 2>&1)
  printf '%s %s\n' "$(date -u +%FT%TZ)" "$(printf '%s' "$out" | grep -iv '^\[' | tail -3 | tr '\n' '|')" >> "$log"
  case "$out" in *"is in use"*) ;; *) exit 0 ;; esac
  sleep 45
done
