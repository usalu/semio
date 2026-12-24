#!/bin/sh
# 🧪️ Usage: gis-tests.sh <workspace Cargo.toml>; tests a workspace package by package under one build slot, because one run over the whole workspace needs more memory than this machine can grant. Prepares once and goes on after a failed package.
[ "$GIS_BUILD_SLOT" = held ] || { GIS_BUILD_SLOT=held exec lockf -k "$HOME/Library/Caches/semio-gis-build.lock" sh "$0" "$@"; }
export GIS_BUILD_SLOT SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}"
here="$(cd "$(dirname "$0")" && pwd)"
cd "$here/../../../../../../../.." || exit 1
manifest="${1#"$PWD/"}"
packages="$(python3 "$here/packages.py" "$manifest")" || exit 1
. "$here/prepare.sh"
failed=
for package in $packages; do
  echo "[gis-tests] $package"
  build test -j 2 --no-fail-fast --manifest-path "$manifest" -p "$package" -- --test-threads=2 || failed="$failed $package"
done
[ -z "$failed" ] && { echo "[gis-tests] all packages passed"; exit 0; }
echo "[gis-tests] failed:$failed"; exit 1
