#!/bin/sh
# ✋️ Holds the last working version of one source folder for everyone's builds while its owner rewrites it.
# Usage (repo root): sh <this file> hold <name> <folder> [<folder with the working version>] | release <name> | list
holds="$HOME/.rb/holds"
case "$1" in
  hold) [ -n "$2" ] && [ -d "$3" ] && mkdir -p "$holds/$2/files" && /usr/bin/rsync -a --delete "${4:-$3}/" "$holds/$2/files/" && printf '%s' "$3" > "$holds/$2/path" && echo "held $2" ;;
  release) [ -n "$2" ] && [ -d "$holds/$2/files" ] && mv "$holds/$2" "$holds/.released-$2-$(date +%H%M%S)" && echo "released $2" ;;
  list) for hold in "$holds"/*; do [ -f "$hold/path" ] && echo "$(basename "$hold"): $(cat "$hold/path")"; done ;;
  *) echo "usage: hold <name> <folder> [<working version>] | release <name> | list" >&2; exit 2 ;;
esac
