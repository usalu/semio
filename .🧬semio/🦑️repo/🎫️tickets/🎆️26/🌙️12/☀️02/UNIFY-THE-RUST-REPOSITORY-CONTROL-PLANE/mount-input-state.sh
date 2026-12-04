#!/bin/bash
set -euo pipefail
ticket=$(cd -- "$(dirname -- "$0")" && pwd -P)
image="$ticket/🗑️generated/graph-state.sparseimage"
volume=semio-input-proof
mountpoint="/Volumes/$volume"
[ ! -e "$mountpoint" ]
if [ ! -f "$image" ]; then
  repo tools exec --light hdiutil -- create -size 12g -type SPARSE -fs 'Case-sensitive APFS' -volname "$volume" "$image"
fi
repo tools exec --light hdiutil -- attach "$image" -nobrowse -owners on
workspace=$(pwd -P)
test -d "$workspace/.cache/b/d/m/j"
mkdir -p "$mountpoint/b/d/m"
dependency_store="$workspace/.cache/b/d/m/j"
fixture_link="$mountpoint/b/d/m/j"
if [ -L "$fixture_link" ]; then
  [ "$(readlink "$fixture_link")" = "$dependency_store" ]
else
  ln -s "$dependency_store" "$fixture_link"
fi
