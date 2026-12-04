#!/usr/bin/env bash
set -euo pipefail

image=/mnt/g/semio-offload/fem-linux-test-cache.ext4
mountpoint=/mnt/semio-cache-check
test -f "$image" && test ! -L "$image"
test "$(stat -c %s "$image")" -eq 0
truncate --size=48G "$image"
mkfs.ext4 -F -q -E nodiscard -L semio-fem-test "$image"
install -d "$mountpoint"
mount -o loop "$image" "$mountpoint"
findmnt -no FSTYPE "$mountpoint"
chown ueli:ueli "$mountpoint"
runuser -u ueli -- mkdir "$mountpoint/cargo" "$mountpoint/cache"
df -h "$mountpoint"
umount "$mountpoint"
