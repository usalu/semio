#!/bin/sh
# 🦀️ Usage: gis-cargo.sh <cargo arguments>, e.g. gis-cargo.sh check -j 3 -p <crate>
# Takes the shared build slot. Absolute paths into the repository become relative, so that they mean the overlay when one is used. While crates of other plugins are missing on this machine it builds in a private overlay with placeholders.
[ "$GIS_BUILD_SLOT" = held ] || { GIS_BUILD_SLOT=held exec lockf -k "$HOME/Library/Caches/semio-gis-build.lock" sh "$0" "$@"; }
export GIS_BUILD_SLOT SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}"
here="$(cd "$(dirname "$0")" && pwd)"
cd "$here/../../../../../../../.." || exit 1
for argument do
  shift
  set -- "$@" "${argument#"$PWD/"}"
done
manifest=Cargo.toml; previous=
for argument do [ "$previous" = --manifest-path ] && manifest="$argument"; previous="$argument"; done
. "$here/prepare.sh"
build "$@"
