#!/usr/bin/env bash
set -euo pipefail

machine=/home/ueli/.local/share/semio/wsl-validation
mountpoint=/mnt/semio-check
install -d -o ueli -g ueli "$machine" "$machine/lower"
install -d "$mountpoint" "$machine/upper" "$machine/work"
mount --bind /mnt/c/semio "$machine/lower"
mount -o remount,bind,ro "$machine/lower"
mount -t overlay overlay -o "lowerdir=$machine/lower,upperdir=$machine/upper,workdir=$machine/work" "$mountpoint"
findmnt -no FSTYPE "$mountpoint"
test -r "$mountpoint/package.json"
printf '%s\n' 'Linux overlay sees the read-only shared source.'
