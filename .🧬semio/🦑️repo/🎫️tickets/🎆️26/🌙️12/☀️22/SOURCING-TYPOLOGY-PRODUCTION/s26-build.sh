#!/bin/bash
# 🏗️ usage: s26-build.sh component <log name> | s26-build.sh site <log name> <output folder>. Builds the release component of sourcing, or the static site from it, in the private build tree S26 with that tree's own tools and caches; nothing leaves this machine. Uses plain directories instead of disk images and runs at utility priority: two kernel panics (WindowServer watchdog, 27 and 28 December) came while images were attached and written.
set -uo pipefail
log="$(cd "$(dirname "$0")" && pwd)/🗑️generated/$2.log"
cd /Users/ueli/t/s26; export PATH="/Users/ueli/t/s26-launch:$PATH"
export SEMIO_BUILD_MODE=release SEMIO_UNIT_CACHE_REMOTE=off SEMIO_OFFLOAD=never SEMIO_LANGUAGE=en SEMIO_NATIVE_STORAGE_BACKEND=directory-partition
case "$1" in
  component) taskpolicy -c utility nice -n 5 repo ./📜️script.ts components describe sourcing --profile release --facet browser --snapshot-sources > "$log" 2>&1 ;;
  site) SEMIO_DEV_STALE_COMPONENT_POLICY=serve taskpolicy -c utility nice -n 5 repo ./📜️script.ts dev build sourcing react release --serve-existing --out "$3" > "$log" 2>&1 ;;
esac
code=$?; echo "EXIT $code" >> "$log"; exit $code
