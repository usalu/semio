#!/bin/sh
# 🧩️ Checks (default) or applies (--apply) the patches for the three red sidecar suites; the reinstall brake joins only when `✋️holds` is in the tree.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$here
while [ ! -d "$root/🧰️framework" ]; do
  [ "$root" != / ] || { echo "no worktree above $here" >&2; exit 1; }
  root=$(dirname "$root")
done
[ -z "${SEMIO_APPLY_ROOT:-}" ] || root=$SEMIO_APPLY_ROOT
patches="bundle-define lazy-reads agent-join census-limit"
holds="$root/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds/🟦️.ts"
if [ -f "$holds" ] && grep -q "export .*selfReinstallBrakeForRootV1" "$holds"; then
  patches="$patches incoming-brake"
else
  echo "incoming-brake left out: ✋️holds is not in the tree"
fi
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
for name in $patches; do
  grep '^+++ b/' "$here/$name.patch" | sed 's|^+++ b/||; s|	.*||' | while read -r file; do
    [ -f "$scratch/$file" ] || { mkdir -p "$scratch/$(dirname "$file")"; cp "$root/$file" "$scratch/$file"; }
  done
  patch -p1 -N -F0 -s -d "$scratch" -i "$here/$name.patch" || { echo "$name does not apply; nothing written" >&2; exit 1; }
done
echo "all apply: $patches"
[ "${1:-}" = --apply ] || { echo "check only; run with --apply to write"; exit 0; }
for name in $patches; do
  patch -p1 -N -F0 -s -d "$root" -i "$here/$name.patch"
  echo "applied $name"
done
