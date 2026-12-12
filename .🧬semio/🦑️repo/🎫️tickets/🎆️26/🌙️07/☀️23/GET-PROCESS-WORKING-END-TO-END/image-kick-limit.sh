#!/bin/bash
# In-place kick (sibling APFS volume mounted and unmounted) per image size: host MiB returned while the main volume stays mounted.
D="$1"; shift
blocks(){ echo $(( $(stat -f %b "$1") * 512 / 1048576 )); }
for S in "$@"; do
  I="$D/k-$S.dmg"; M="$D/km-$S"; mkdir -p "$M"
  diskutil image create blank --format RAW --size "$S" --fs APFS --volumeName scratch "$I" >"$D/create.log" 2>&1 || { echo "$S create-failed"; rmdir "$M"; continue; }
  diskutil image attach --nobrowse --mountPoint "$M" "$I" >"$D/attach.log" 2>&1
  C=$(grep Apple_APFS_Container "$D/attach.log" | awk '{print $1}')
  mount | grep -q " on $M " || { echo "$S not-mounted"; rm -f "$I"; rmdir "$M"; continue; }
  dd if=/dev/urandom of="$M/f" bs=1m count=1024 2>/dev/null; sync; b1=$(blocks "$I")
  rm "$M/f"; sync; sleep 2; b2=$(blocks "$I")
  diskutil apfs addVolume "$C" "Case-sensitive APFS" semio-trim >"$D/add.log" 2>&1
  V=$(grep -o "disk[0-9]*s[0-9]*" "$D/add.log" | tail -1)
  diskutil unmount "$V" >/dev/null 2>&1; sleep 2
  diskutil apfs deleteVolume "$V" >/dev/null 2>&1; sleep 2; b3=$(blocks "$I")
  echo "size=$S written=$b1 deleted=$b2 after-kick=$b3 (container $C volume $V)"
  hdiutil detach "$M" >/dev/null 2>&1; sleep 1; rm -f "$I"; rmdir "$M" 2>/dev/null
done
rm -f "$D/create.log" "$D/attach.log" "$D/add.log"
