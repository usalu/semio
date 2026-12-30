#!/bin/sh
# 🧩️ Checks (default) or applies (--apply) the patch group cache-retirement-tests.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$here
while [ ! -d "$root/🧰️framework" ]; do
  [ "$root" != / ] || { echo "no worktree above $here" >&2; exit 1; }
  root=$(dirname "$root")
done
[ -z "${SEMIO_APPLY_ROOT:-}" ] || root=$SEMIO_APPLY_ROOT
write=""
patches=""
for word in "$@"; do
  case $word in --apply) write=1 ;; *) patches="$patches $word" ;; esac
done
[ -n "$patches" ] || patches="cache-retirement-tests"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
for name in $patches; do
  awk '/^--- \/dev\/null/{getline; sub(/^\+\+\+ b\//,""); sub(/\t.*/,""); print}' "$here/$name.patch" | while read -r file; do
    [ ! -e "$root/$file" ] || { echo "$name creates a file that already exists: $file; nothing written" >&2; exit 1; }
  done
  grep '^--- a/' "$here/$name.patch" | sed 's|^--- a/||; s|	.*||' | while read -r file; do
    [ -f "$scratch/$file" ] || { mkdir -p "$scratch/$(dirname "$file")"; cp "$root/$file" "$scratch/$file"; }
  done
  patch -p1 -N -F0 -E -s -d "$scratch" -i "$here/$name.patch" || { echo "$name does not apply; nothing written" >&2; exit 1; }
done
echo "all apply:$patches"
[ -n "$write" ] || { echo "check only; run with --apply to write"; exit 0; }
for name in $patches; do
  patch -p1 -N -F0 -E -s -d "$root" -i "$here/$name.patch"
  echo "applied $name"
done
