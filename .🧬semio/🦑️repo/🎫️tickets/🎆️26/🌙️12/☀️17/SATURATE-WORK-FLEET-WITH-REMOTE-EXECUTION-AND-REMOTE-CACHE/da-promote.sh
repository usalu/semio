#!/bin/sh
cd /Users/ueli/Documents/semio
D=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/🗑️generated/da"
mkdir -p "$D"
for n in 1 2 3 4 5 6 7 8; do
  SEMIO_REPO_SEAL=promote env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo tools setup all --language=en > "$D/promote-$n.txt" 2>&1
  grep -q "Not promoted\|is not promoted\|promotion of the live tree failed" "$D/promote-$n.txt" || break
  sleep 20
done
echo "promoted-after $n"
