#!/bin/sh
out="$1"; mkdir -p "$out"
while :; do
 for f in /Users/ueli/Documents/semio/.cache/f/ready/slice/*/slice-memory.json /Users/ueli/Documents/semio/.cache/f/slice-memory.json; do
  [ -f "$f" ] && cp "$f" "$out/$(date +%H%M%S)-$(basename "$(dirname "$f")").json" 2>/dev/null
 done
 sleep 20
done
