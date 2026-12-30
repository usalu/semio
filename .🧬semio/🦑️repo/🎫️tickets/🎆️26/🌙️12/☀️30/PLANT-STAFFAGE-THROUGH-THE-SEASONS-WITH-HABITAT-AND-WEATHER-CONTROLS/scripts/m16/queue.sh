#!/bin/bash
# 📮️ Sends the jobs of a list file to the render server one after the other; a line is: <log name> <render.sh arguments…> with `@` for the scratch folder of m16.
T='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS'
out="$T/🗑️generated/m16"
cd /Users/ueli/Documents/semio
while read -r name rest; do
  [ -z "$name" ] && continue
  eval "set -- ${rest//@/\"\$out\"}"
  "$T/render.sh" "$@" > "$out/$name.log" 2>&1
  echo "$(date +%T) $name exit $?"
done < "$1"
