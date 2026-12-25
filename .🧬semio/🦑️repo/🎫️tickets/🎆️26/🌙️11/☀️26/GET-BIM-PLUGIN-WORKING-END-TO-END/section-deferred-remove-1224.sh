#!/bin/sh
# Takes the deferred section view and its two follow-ups out of the build tree again (only that).
# Usage: sh section-deferred-remove-1224.sh [--dry-run]   (tree: $CCX, default ~/.frz/ccx)
# The dry run tries the three reverses in order on a throwaway copy of the touched files.
set -e
here="$(cd "$(dirname "$0")" && pwd)"
tree="${CCX:-$HOME/.frz/ccx}"
patches="section-never-started-1224-ccx-reviewed section-state-1224-ccx-reviewed section-deferred-1224-ccx-reviewed"
reverse() { for p in $patches; do patch -p1 --binary -E -F0 -R -f -i "$here/$p.patch"; done; }
copy="$(mktemp -d)"
trap 'rm -rf "$copy"' EXIT
for p in $patches; do sed -n 's/^+++ b\///p' "$here/$p.patch"; done | cut -f1 | sort -u | while IFS= read -r f; do
  if [ -f "$tree/$f" ]; then mkdir -p "$copy/$(dirname "$f")"; cp "$tree/$f" "$copy/$f"; fi
done
(cd "$copy" && reverse >/dev/null)
[ "$1" = "--dry-run" ] || (cd "$tree" && reverse)
echo ok
