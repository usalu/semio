#!/bin/sh
# 💽️ Mounts the rust cache volume (cargo home of all native norm builds) again whenever it is gone while its image is still attached. The device is read from hdiutil each time.
R=/Users/ueli/Documents/semio/.cache/b/r
while :; do
  if ! mount | grep -q "$R/m "; then
    D=$(hdiutil info | awk -v i="$R/fixed.dmg" '/^image-path/{on=($3==i)} on&&/41504653-0000-11AA/{print $1; exit}')
    if [ -n "$D" ]; then /sbin/mount -t apfs -o nobrowse,nodev,nosuid,noowners "$D" "$R/m" && echo "$(date +%T) mounted $D again"
    else echo "$(date +%T) image not attached"; exit 1; fi
  fi
  sleep 5
done
