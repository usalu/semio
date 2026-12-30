#!/bin/bash
# 🏃️ m13: build | check | sheet | view for one plant, drafts in 🗑️generated/m13. Previews and checks go through the render server (T/render.sh).
# Usage: run.sh build <asset> | check <asset> [--static --attach …] | sheet <asset> [preview arguments] | view <asset> [pixels]
T="$(cd "$(dirname "$0")/../.." && pwd)"; G="$T/🗑️generated/m13"; mkdir -p "$G"
cmd="$1"; a="$2"; shift 2
case "$cmd" in
  build) node "$T/scripts/m13/$a.ts" "$G/$a.json" ;;
  check) cd /Users/ueli/Documents/semio && "$T/render.sh" check --asset "$a" --season "$G/$a.json" "$@" ;;
  sheet) cd /Users/ueli/Documents/semio && "$T/render.sh" preview --asset "$a" --season "$G/$a.json" --out "$G/$a" "$@" 2>&1 | grep -E "refused|rror|\.png$" | sed "s#.*/##" ;;
  view) f=$(ls -t "$G/$a"/*.png | head -1); sips -Z "${1:-1900}" "$f" --out "$G/view.png" >/dev/null 2>&1; sips -g pixelWidth -g pixelHeight "$G/view.png" | tail -2 | tr '\n' ' ' ;;
esac
