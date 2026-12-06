#!/bin/bash
# One-off live-host migration: re-attach every cache image mounted under ~/Documents at ~/.l/<id>/m/<letter>.
W=/Users/ueli/Documents/semio; X=/Users/ueli/.l/3f08/m; LOG=${1:-/dev/stdout}
exec >"$LOG" 2>&1
set -u
detach(){ timeout 60 /usr/bin/hdiutil detach -force "$1" || { echo "detach failed $1"; return 1; }; }
dev_of(){ /sbin/mount | awk -v p="$1" '$3==p{print $1}'; }
# nested first (deepest paths first)
for mp in $(/sbin/mount | awk -v w="$W/.cache/b/" 'index($3,w)==1{print $3}' | awk '{print length($0) " " $0}' | sort -rn | cut -d' ' -f2-); do
  echo "detach $mp"; d=$(dev_of "$mp"); [ -n "$d" ] && detach "$d"
done
/sbin/mount | grep -c "$W/.cache" || true
mkdir -p "$X"
for l in o t l n r d p g; do
  img="$W/.cache/b/$l/fixed.dmg"; mp="$X/$l"; mkdir -p "$mp"
  echo "attach $l"; timeout 120 /usr/sbin/diskutil image attach --nobrowse --mountOptions owners --mountPoint "$mp" "$img" || echo "ATTACH FAILED $l"
done
echo done
