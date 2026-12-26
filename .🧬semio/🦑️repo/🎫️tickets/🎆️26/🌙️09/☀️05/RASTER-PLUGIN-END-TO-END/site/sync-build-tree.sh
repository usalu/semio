#!/bin/bash
# 🔁️ Brings the site build tree to a source tree and applies the site-only patch: bash sync-build-tree.sh <source tree> [build tree]
# Generated catalog and component descriptor files are left alone: the build tree's own session and describe steps write them.
set -eu
SOURCE=${1:?source tree}
APP=${2:-/private/tmp/p6/app}
HERE=$(cd "$(dirname "$0")" && pwd)
rsync -rlc --exclude='.cache' --exclude='node_modules' --exclude='.git' --exclude='*.lock' --exclude='/fill.jsonl' --exclude='/parse_one.rs' --exclude='/.claude' --exclude='/target' \
  --exclude='/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated' --exclude='/🌎️hub/🧩️compositions/🖨️raster/🧩️component/🔣️.json' --exclude='/🌎️hub/🧩️compositions/🖨️raster/🧩️component/🛂️.descriptor.semio' \
  "$SOURCE/" "$APP/"
cd "$APP"
# The root script of the build tree must be the source's before the patch, like every other patched file.
if ! patch -p1 --forward --batch --dry-run < "$HERE/site-only.patch" >/dev/null; then
  echo "error: site-only.patch does not apply to $SOURCE; nothing was patched" >&2
  patch -p1 --forward --batch --dry-run < "$HERE/site-only.patch" >&2 || true
  exit 1
fi
patch -p1 --forward --batch --no-backup-if-mismatch < "$HERE/site-only.patch"
