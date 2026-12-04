#!/usr/bin/env bash
set -euo pipefail

machine=/home/ueli/.local/share/semio/wsl-validation
mountpoint=/mnt/semio-check
storage=/mnt/semio-cache-check
image=/mnt/g/semio-offload/fem-linux-test-cache.ext4
test -x "$machine/bin/repo"
test -f "$image" && test ! -L "$image"
test "$(blkid -p -s LABEL -o value "$image")" = semio-fem-test
install -d "$mountpoint" "$storage"
mount --bind /mnt/c/semio "$mountpoint"
mount -o remount,bind,ro "$mountpoint"
findmnt -no OPTIONS "$mountpoint" | grep -qw ro
mapfile -t attached < <(losetup -j "$image" -O NAME --noheadings)
if (( ${#attached[@]} == 1 )); then
  mount -o ro "${attached[0]}" "$storage"
else
  test "${#attached[@]}" -eq 0
  mount -o loop,ro "$image" "$storage"
fi
linux_modules="$storage/cache/b/d/m/j/4cf6b0dd2ad013747e0d/node_modules"
installed="$(realpath /mnt/c/semio/node_modules)"
case "$installed" in
  /mnt/c/semio/.cache/b/d/m/j/*/node_modules) ;;
  *) exit 4 ;;
esac
test -f "$linux_modules/ajv/package.json" && test -f "$linux_modules/lodash/package.json"
mount --bind "$linux_modules" "$installed"
mount -o remount,bind,ro "$installed"
mount --bind "$machine/cache" "$mountpoint/.cache"
cd "$mountpoint"
project='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine'
native_path=/home/ueli/.local/bin:/home/ueli/.cargo/bin:/usr/local/bin:/usr/bin:/bin
if (( $# > 0 )); then
  ticket="$(dirname "$0")"
  generated="$mountpoint${ticket#/mnt/c/semio}"/🗑️generated
  test -d "$generated" && test ! -L "$generated"
  mount -t tmpfs -o "mode=0700,uid=$(id -u ueli),gid=$(id -g ueli),size=128m" tmpfs "$generated"
  runuser -u ueli -- env "PATH=$native_path" "TMPDIR=$generated" "SEMIO_TOOL_PYTHON=/usr/bin/python3" "SEMIO_WORKSPACE_ROOT=$mountpoint" "$machine/bin/repo" --lang=en tools exec --light bun -- test --timeout 40000 "$@"
  exit
fi
runuser -u ueli -- env "PATH=$native_path" "SEMIO_WORKSPACE_ROOT=$mountpoint"   "$machine/bin/repo" --lang=en tools exec --light bun -- test --timeout 40000   "./$project/🧱️elements/🔌️PluginRuntime/🧵️turn-dispatch/request-timers.test.ts"   "./$project/🧪️tests/📥️inbound-request/🟦️.ts"   "./$project/🎯️targets/🧊️wgpu/🐚️plugin-bridge/⏱️timers/🧪️tests/🟦️.test.ts"
