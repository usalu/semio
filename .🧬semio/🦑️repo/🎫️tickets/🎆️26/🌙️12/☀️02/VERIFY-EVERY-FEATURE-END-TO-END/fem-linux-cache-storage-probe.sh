#!/usr/bin/env bash
set -euo pipefail

image=/mnt/g/semio-offload/fem-linux-cache-probe.img
mountpoint=/mnt/semio-cache-check
test -f "$image" && test ! -L "$image"
test "$(stat -c %s "$image")" -eq 134217728
mkfs.ext4 -F -q "$image"
install -d "$mountpoint"
mount -o loop "$image" "$mountpoint"
findmnt -no FSTYPE "$mountpoint"
printf '%s\n' linux-cache-probe > "$mountpoint/check"
sync -f "$mountpoint/check"
test "$(cat "$mountpoint/check")" = linux-cache-probe
umount "$mountpoint"
