#!/bin/sh
# 🩹️ Undoes the part of the stale-copy sync the build copy cannot compile: the wfc plugin and the step geometry file go back to their state before the sync (our own earlier edits included). Run between builds: NATIVE_FIRST=1 NATIVE_NEXT=1 sh native-cargo.sh --hold sh apply-sync-repair.sh
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; G="$T/🗑️generated/sync-repair"; C=.cache/native-mcp/src
P='✏️s/🔌️plugins/🀄️wfc'
rm -rf "$G/before"; mkdir -p "$G/before" && tar -xf "$G/wfc-copy-backup.tar" -C "$G/before" || exit 1
rsync -a --delete --checksum --exclude Cargo.lock "$G/before/$P/" "$C/$P/" || exit 1
W='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/🚪️io/📐️geometry'
cp "$G/step.rs" "$C/$W/🦀️.rs" || exit 1
rm -rf "$G/before"
echo "applied: wfc and step geometry of the build copy are as before the sync"
