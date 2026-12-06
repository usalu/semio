#!/bin/bash
# Live host: move the machine state of /Users/ueli/Documents/semio to the unprotected default directory and attach every image there.
W=/Users/ueli/Documents/semio; S=/Users/ueli/Library/Caches/semio/state/3f08bbea; X=/Users/ueli/.l/3f08/m
exec >"${1:-/dev/stdout}" 2>&1
for l in o l n r d p g; do
  d=$(/sbin/mount | awk -v p="$X/$l" '$3==p{print $1}')
  [ -n "$d" ] && { echo "detach $l"; timeout 90 /usr/bin/hdiutil detach -force "$d" 2>&1 | grep -v WARN; }
  rmdir "$X/$l" 2>/dev/null
done
mkdir -p "$S/b"
for e in "$W"/.cache/* "$W"/.cache/.metadata_never_index; do
  n=$(basename "$e"); [ "$n" = b ] && continue; [ -e "$S/$n" ] || mv "$e" "$S/$n" && echo "moved $n"
done
for l in o l n r d p g c; do [ -e "$W/.cache/b/$l" ] && { [ -e "$S/b/$l" ] || mv "$W/.cache/b/$l" "$S/b/$l" && echo "moved b/$l"; }; done
mkdir -p "$S/b/t/m"; cp -c "$W/.cache/b/t/fixed.dmg" "$S/b/t/fixed.dmg" && cp -p "$W/.cache/b/t/image.json" "$S/b/t/image.json" && echo "cloned b/t"
for l in o l n r d p g t; do
  [ -f "$S/b/$l/fixed.dmg" ] || continue
  echo "attach $l"; timeout 120 /usr/sbin/diskutil image attach --nobrowse --mountOptions owners --mountPoint "$S/b/$l/m" "$S/b/$l/fixed.dmg" | tail -1 || echo "ATTACH FAILED $l"
done
echo done
