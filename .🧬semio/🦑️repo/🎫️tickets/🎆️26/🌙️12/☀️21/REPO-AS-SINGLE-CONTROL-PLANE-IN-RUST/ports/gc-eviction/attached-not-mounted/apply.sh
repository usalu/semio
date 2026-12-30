#!/bin/sh
# Checks that change.patch applies to the live tree; writes it only with --apply.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$here
while [ ! -f "$root/CLAUDE.md" ]; do root=$(dirname "$root"); [ "$root" != / ] || { echo "no repository root above $here" >&2; exit 2; }; done
cd "$root"
patch -p1 --dry-run --forward --batch < "$here/change.patch"
[ "${1-}" = --apply ] || { echo "checked, nothing written (--apply writes)"; exit 0; }
patch -p1 --forward --batch < "$here/change.patch"
