#!/bin/bash
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
G="$PWD/$T/🗑️generated/en1998-carve"
export SEMIO_OFFLOAD=distribute
hold() { while [ -e "$T/🗑️generated/HOLD-HEAVY" ]; do sleep 20; done; }
log() { echo "$(date +%H:%M:%S) $*" >> "$G/pipeline.log"; }
: > "$G/pipeline.log"
while ! grep -q '^rc=' "$G/deps-cargo4.log" 2>/dev/null; do sleep 20; done; log "deps-cargo $(tail -1 "$G/deps-cargo4.log")"
hold; "$T/en1998-carve/restage.sh" || { log "restage failed"; exit 1; }; log "restaged"
for w in "✏️s/🔌️plugins/📕️norm/🏭️bridge" "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998" "🌎️hub" "✏️s/🧑‍💻dev/🧹️fixture-sweep"; do
  hold
  repo stage cargo "$G/stage" --store=shared --configuration=prototype -- metadata --offline --locked --format-version 1 --manifest-path "$w/Cargo.toml" > "$G/lockv-$(basename "$w").log" 2>&1; log "locked-check $w rc=$?"
done
for i in 1 2 3 4; do
  hold; "$T/en1998-carve/restage.sh" || { log "restage failed"; exit 1; }
  repo land check "$G/stage" > "$G/check8.log" 2>&1; rc=$?; log "check $i rc=$rc"
  [ $rc = 0 ] && break
  grep -q 'Stale base\|changed on the live tree while it ran\|no capacity grant' "$G/check8.log" || [ $rc = 137 ] || exit 1
done
[ $rc = 0 ] || exit 1
hold; "$T/en1998-carve/restage.sh" || exit 1
repo land "$G/stage" > "$G/land1.log" 2>&1; log "land rc=$?"
