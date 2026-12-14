#!/bin/sh
# usage: walker.sh <asset json> <label>  (run under repo capacity run): exports cast walker-line against a scratch catalog holding that asset file, prints the frame hashes
here=$(cd "$(dirname "$0")" && pwd)
live="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
gen="$here/../🗑️generated/walker/$2"
rm -rf "$gen"; mkdir -p "$gen/catalog"
for d in "$live"/*; do case "$d" in */👤️humans) ;; *) ln -s "$d" "$gen/catalog/$(basename "$d")";; esac; done
mkdir -p "$gen/catalog/👤️humans"
for d in "$live"/👤️humans/*; do ln -s "$d" "$gen/catalog/👤️humans/$(basename "$d")"; done
rm "$gen/catalog/👤️humans/walking-commuter"
cp -R "$live/👤️humans/walking-commuter" "$gen/catalog/👤️humans/walking-commuter"
cp "$1" "$gen/catalog/👤️humans/walking-commuter/🔣️.json"
GEN="$gen" exec repo tools exec bun -- "$here/walker.ts"
