#!/bin/sh
# usage: land.sh staged target ; refuses when the live target changed since staging (a hash line may carry a name or not); a target that does not exist yet is created
if [ -e "$2" ]; then
 h=$(shasum -a 256 "$2" | cut -d' ' -f1)
 grep -q "^$h\([ ]\|$\)" "$(dirname "$0")/live-hashes.txt" || { echo "TARGET CHANGED: $2"; exit 1; }
fi
cp "$1" "$2.landing" && mv "$2.landing" "$2" && shasum -a 256 "$2" | cut -d' ' -f1 >> "$(dirname "$0")/landed.txt"; echo "landed $2"
