#!/bin/bash
# 📸️ Renders sheets of a built draft through the render server, each up to three times until its PNG is written: shot.sh <asset> <name> <"scale:viewpoint …"> [preview args…]; prints the PNG paths.
T="$(cd "$(dirname "$0")/../.." && pwd)"
asset="$1"; name="$2"; specs="$3"; shift 3
G="$T/🗑️generated/m11"; cd /Users/ueli/Documents/semio
for spec in $specs; do
  out="$G/$asset/$name/${spec/:/-}"; rm -rf "$out"; mkdir -p "$out"
  for try in 1 2 3; do
    "$T/render.sh" preview --asset "$asset" --season "$G/$asset.json" --scale "${spec%%:*}" --viewpoint "${spec##*:}" --out "$out" "$@" 2>&1 | grep -v '\.svg$' | grep -v '^ *at ' | cut -c150-500
    ls "$out"/*.png >/dev/null 2>&1 && break
  done
done
