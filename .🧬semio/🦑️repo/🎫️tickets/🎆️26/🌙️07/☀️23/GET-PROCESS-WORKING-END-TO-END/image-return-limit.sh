#!/bin/bash
# Measures, per image size, how many host MiB a RAW APFS image gives back after 1 GiB is written and deleted:
# while mounted, after trim, after detach and after one more attach+detach cycle (unmap-on-attach).
D="$1"; shift
blocks(){ echo $(( $(stat -f %b "$1") * 512 / 1048576 )); }
for S in "$@"; do
  I="$D/t-$S.dmg"; M="$D/m-$S"; mkdir -p "$M"
  diskutil image create blank --format RAW --size "$S" --fs APFS --volumeName scratch "$I" >"$D/create.log" 2>&1 || { echo "$S create-failed: $(tail -1 "$D/create.log")"; rmdir "$M"; continue; }
  diskutil image attach --nobrowse --mountPoint "$M" "$I" >"$D/attach.log" 2>&1
  mount | grep -q " on $M " || { echo "$S not-mounted: $(tail -1 "$D/attach.log")"; rm -f "$I"; rmdir "$M"; continue; }
  b0=$(blocks "$I")
  dd if=/dev/urandom of="$M/f" bs=1m count=1024 2>/dev/null; sync; b1=$(blocks "$I")
  rm "$M/f"; sync; sleep 3; b2=$(blocks "$I")
  diskutil apfs trim "$M" >/dev/null 2>&1; sleep 2; b2t=$(blocks "$I")
  hdiutil detach "$M" >/dev/null 2>&1; sleep 2; b3=$(blocks "$I")
  diskutil image attach --nobrowse --mountPoint "$M" "$I" >/dev/null 2>&1; sleep 3; hdiutil detach "$M" >/dev/null 2>&1; sleep 2; b4=$(blocks "$I")
  echo "size=$S MiB-allocated: empty=$b0 written=$b1 deleted-mounted=$b2 trim-mounted=$b2t detached=$b3 reattach-cycle=$b4"
  rm -f "$I"; rmdir "$M" 2>/dev/null
done
rm -f "$D/create.log" "$D/attach.log"
