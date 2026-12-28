#!/bin/sh
# 🖼️ The one supervised real run of the image stage (main session's word, 28 December): lists all attached images before and after; clears only what the run itself recorded, by device, and only while that device still holds the recorded image.
# Usage, from the checkout root, through hub-slot.py: sh image-trial.sh <stage> <list> <log folder>
here=$(dirname "$0"); out=$3; mkdir -p "$out"; rm -f "$out/before.json" "$out/after.json" "$out/final.json"
free=$(df -g . | awk 'NR==2{print $4}'); echo "free on the hub: $free GiB" | tee "$out/trial.txt"
[ "$free" -ge 20 ] || { echo "not started: less than 20 GiB free" | tee -a "$out/trial.txt"; exit 9; }
python3 -I "$here/list-attached-images.py" snapshot "$out/before.json" > /dev/null || { echo "not started: no list before" | tee -a "$out/trial.txt"; exit 9; }
SEMIO_LEASE_REGISTRY_DIRECTORY=$(mktemp -d /private/tmp/kick-registry.XXXXXX); export SEMIO_LEASE_REGISTRY_DIRECTORY
sh "$here/fast-check.sh" "$1" "$2" "$out"; code=$?
python3 -I "$here/list-attached-images.py" snapshot "$out/after.json" > /dev/null
python3 -I "$here/list-attached-images.py" diff "$out/before.json" "$out/after.json" > "$out/diff.txt"; cat "$out/diff.txt" | tee -a "$out/trial.txt"
grep '^trial-device /dev/disk' "$out/tests.log" | sort -u | while read -r _ device image; do
  case "$image" in */fixed.dmg|*/*.dmg) ;; *) continue ;; esac
  if grep -qF "image $image | $device |" "$out/after.json" && ! grep -qF "image $image |" "$out/before.json"; then echo "left by the run, detached: $device $image" | tee -a "$out/trial.txt"; /usr/bin/hdiutil detach "$device" 2>&1 | tee -a "$out/trial.txt"; fi
done
python3 -I "$here/list-attached-images.py" snapshot "$out/final.json" > /dev/null; echo "difference at the end:" >> "$out/trial.txt"; python3 -I "$here/list-attached-images.py" diff "$out/before.json" "$out/final.json" | tee -a "$out/trial.txt"
echo "check exit $code" | tee -a "$out/trial.txt"; exit $code
