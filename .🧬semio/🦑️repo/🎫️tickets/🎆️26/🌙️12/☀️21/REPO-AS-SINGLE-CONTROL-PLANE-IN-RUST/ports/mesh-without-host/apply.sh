#!/bin/sh
# 🧩️ Checks (default) or applies (--apply) mesh-without-host, which is built on top of holder-shared-mesh-2.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$here
while [ ! -d "$root/🧰️framework" ]; do
  [ "$root" != / ] || { echo "no worktree above $here" >&2; exit 1; }
  root=$(dirname "$root")
done
[ -z "${SEMIO_APPLY_ROOT:-}" ] || root=$SEMIO_APPLY_ROOT
base="$here/../holder-shared-mesh-2/holder-shared-mesh-2.patch"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cat "$base" "$here/mesh-without-host.patch" | grep '^+++ b/' | sed 's|^+++ b/||; s|	.*||' | sort -u | while read -r file; do
  [ ! -f "$root/$file" ] || { mkdir -p "$scratch/$(dirname "$file")"; cp "$root/$file" "$scratch/$file"; }
done
live=1
if patch -p1 -N -F0 --dry-run -s -d "$scratch" -i "$base" >/dev/null 2>&1; then
  patch -p1 -N -F0 -E -s -d "$scratch" -i "$base"
  live=""
fi
patch -p1 -N -F0 -E -s -d "$scratch" -i "$here/mesh-without-host.patch" || { echo "mesh-without-host does not apply; nothing written" >&2; exit 1; }
if [ -n "$live" ]; then echo "applies (holder-shared-mesh-2 is live)"; else echo "applies on top of holder-shared-mesh-2 (not live yet)"; fi
[ "${1:-}" = --apply ] || { echo "check only; run with --apply to write"; exit 0; }
[ -n "$live" ] || { echo "apply holder-shared-mesh-2 first; nothing written" >&2; exit 1; }
patch -p1 -N -F0 -E -s -d "$root" -i "$here/mesh-without-host.patch"
echo "applied mesh-without-host"
