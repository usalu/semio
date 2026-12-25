#!/bin/sh
# 🌎️ Usage: hub-runtime.sh <cargo arguments>. Runs Cargo in the hub workspace inside a private overlay whose Cargo.lock files are refreshed first; nothing reaches the live tree.
[ "$GIS_BUILD_SLOT" = held ] || { GIS_BUILD_SLOT=held exec lockf -k "$HOME/Library/Caches/semio-gis-build.lock" sh "$0" "$@"; }
export SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}"
here="$(cd "$(dirname "$0")" && pwd)"
cd "$here/../../../../../../../.." || exit 1
stage="$HOME/Library/Caches/semio-gis-hub-stage"
python3 "$here/gap-stage.py" "$PWD" "$stage" || exit 1
repo stage lock "$stage" --stale || exit 1
command="$1"
shift
exec repo stage cargo "$stage" --store=shared --configuration=prototype -- "$command" --manifest-path 🌎️hub/Cargo.toml "$@"
