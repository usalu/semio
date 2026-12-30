#!/bin/bash
# 🔁️ Waits for the running start-build.sh to end, then continues the build on another sealed capture that differs in Rust sources only. Usage: restart-build-on.sh <pid> <capture> <log>
set -u
ticket="$(cd "$(dirname "$0")" && pwd)"; bash "$ticket/hold-copy.sh" "$2" & hold=$!; trap 'kill $hold 2>/dev/null' EXIT
while kill -0 "$1" 2>/dev/null; do sleep 5; done
echo "$2" > "$ticket/🗑️generated/snapshot-taken"; : > "$ticket/🗑️generated/locks-resolved-${2##*/}"
mkdir -p "$ticket/🗑️generated/earlier"; for file in "$3".describe.*; do [ -e "$file" ] && mv "$file" "$ticket/🗑️generated/earlier/before-${2##*/}-${file##*.}.log"; done
echo "RESTART $(date +%T) on $2" > "$3"
exec bash "$ticket/start-build.sh" generation3d "$3"
