#!/bin/sh
# 🔌️ Mounts the compiler partition and its build folder again when their images are attached but not mounted; no session does that since the reboot of 19 December, and an unmounted store reads as empty.
# Prints nothing when both are mounted. Exit 1: an image exists that could not be mounted.
root=/Users/ueli/Documents/semio/.cache/b/r
volume() { hdiutil info | awk -v image="$1" '$1=="image-path" { hit = ($3 == image) } hit && $2 ~ /^41504653-/ { print $1; exit }'; }
ensure() {
  [ -f "$1" ] || return 0
  mount | grep -qF " on $2 (" && return 0
  disk=$(volume "$1"); [ -n "$disk" ] && [ -d "$2" ] || { echo "not attached: $1" >&2; return 1; }
  diskutil mount nobrowse -mountPoint "$2" "$disk"
}
ensure "$root/fixed.dmg" "$root/m" || exit 1
for image in "$root"/s/*/fixed.dmg; do lane=$(basename "$(dirname "$image")"); ensure "$image" "$root/m/u/l/$lane" || exit 1; done
