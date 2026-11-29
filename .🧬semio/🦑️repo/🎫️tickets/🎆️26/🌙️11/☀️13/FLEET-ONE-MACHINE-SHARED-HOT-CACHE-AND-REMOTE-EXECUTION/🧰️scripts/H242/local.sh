#!/bin/zsh
# usage (cwd = checkout): STAGE=stage-A ALSO=regex local.sh <tag>   builds the overlay, runs each touched test file on this machine one process at a time while the load is below 45, deletes the overlay
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
G="$T/wave-1127/🗑️generated/H242"; tag=$1; out="$G/$tag.local"; : > "$out"
trap 'rm -rf "$T/🧰️scripts/H242/proof"' EXIT
python3 "$T/🧰️scripts/H242/make-proof.py" "$T/🧰️scripts/H242/proof" "$SP/H242/$STAGE" > "$G/$tag.all" || exit 1
for tf in $(cat "$G/$tag.all"); do
  d="/Users/ueli/Documents/semio/$(dirname $tf)"
  sed -i '' -e "s#join(here,\"🐍️.py\")#\"$d/🐍️.py\"#g" -e "s#join(here,\"🔣️.json\")#\"$d/🔣️.json\"#g" "$tf" 2>/dev/null
done
for tf in $(cat "$G/$tag.all"); do
  if [ -n "$ONLY" ] && ! print -r -- "$tf" | grep -qE "$ONLY"; then continue; fi
  while [ "$(sysctl -n vm.loadavg | awk '{print int($2)}')" -ge 45 ]; do sleep 20; done
  echo "=== $tf" >> "$out"
  SEMIO_LANGUAGE=en SEMIO_TEST_FILE_OFFLOAD=never repo test-file "$tf" >> "$out" 2>&1
  echo "=== exit $?" >> "$out"
done
echo finished >> "$out"
