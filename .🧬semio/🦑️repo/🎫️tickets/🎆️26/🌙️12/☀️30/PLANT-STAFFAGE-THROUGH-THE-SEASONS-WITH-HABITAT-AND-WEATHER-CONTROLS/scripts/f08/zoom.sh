#!/bin/bash
# 🔍️ zoom.sh <asset> <tile label, e.g. leaf-out or flowering_plan> <x> <y> <w> <h> [zoom] [out]: a part of one proof tile (shares 0..1) enlarged into T/🗑️generated/f08/<out, default z>.png.
T="$(cd "$(dirname "$0")/../.." && pwd)"
tile=$(ls "$T/🗑️generated/proof/tiles/$1/" | grep -E "^$2-[0-9]+\.png$" | head -1)
[ -n "$tile" ] || { echo "no tile $2 of $1"; exit 1; }
node "$T/scripts/f08/crop.mjs" "$T/🗑️generated/proof/tiles/$1/$tile" "$T/🗑️generated/f08/${8:-z}.png" "$3" "$4" "$5" "$6" "${7:-2}"
