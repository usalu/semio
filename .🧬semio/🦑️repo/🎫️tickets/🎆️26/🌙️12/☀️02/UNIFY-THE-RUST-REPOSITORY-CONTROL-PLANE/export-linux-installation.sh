#!/bin/sh
set -eu

export PATH=/usr/bin:/usr/sbin:/bin:/sbin
bb() { /usr/bin/busybox "$@"; }
trap 'bb sync; bb poweroff -f' EXIT
bb mount -t proc proc /proc
bb mount -t sysfs sys /sys
bb mount -t devtmpfs dev /dev
bb mkdir -p /modules /data /output
modprobe virtio_blk
modprobe squashfs
bb mount -t squashfs -o ro /dev/vdb /modules
bb mount --bind /modules/modules /usr/lib/modules
modprobe ext4
modprobe virtiofs
bb mount -t ext4 -o ro,noload /dev/vda /data
bb mount -t virtiofs export /output
bb grep -E ' /data ' /proc/mounts | bb grep -Eq ' ro(,| )'
home=/data/home
generation=$(bb cat /generation)
digest=$(bb cat /frontend-digest)
root="$home/.local/share/semio/repo"
stored="$root/g/$generation"
test -f "$root/current.json"
test -f "$stored/pair.json"
test -f "$stored/repo"
test ! -L "$stored/repo"
test ! -e "$stored/repo-build"
printf '%s  %s\n' "$digest" "$stored/repo" | bb sha256sum -c -
printf '%s  %s\n' "$digest" "$home/.local/bin/repo" | bb sha256sum -c -
bb cp "$root/current.json" "$output/current.json"
bb cp "$stored/pair.json" "$output/pair.json"
bb cp "$stored/repo" "$output/repo"
bb chmod 755 "$output/repo"
echo SEMIO_RETAINED_LINUX_INSTALLATION_PASS
