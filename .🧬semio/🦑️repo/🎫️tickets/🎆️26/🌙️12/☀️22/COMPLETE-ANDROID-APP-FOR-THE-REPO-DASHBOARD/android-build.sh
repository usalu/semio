#!/bin/sh
set -eu
root=/Users/ueli/Documents/semio
ticket=$(cd "$(dirname "$0")" && pwd)
app="$root/🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android"
cache="$root/.cache/mobile"
export SEMIO_MOBILE_BUILD_DIR="$cache/android"
mkdir -p "$cache"
cd "$cache"
exec /usr/bin/lockf -k "$cache/build.lock" sh "$ticket/android-probe.sh" "$app" --project-cache-dir "$cache/gradle" -Pkotlin.project.persistent.dir="$cache/kotlin" "$@"
