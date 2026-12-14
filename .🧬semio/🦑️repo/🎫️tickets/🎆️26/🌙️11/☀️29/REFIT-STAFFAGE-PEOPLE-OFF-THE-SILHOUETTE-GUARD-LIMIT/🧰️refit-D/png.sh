#!/bin/zsh
# 🖼️ Pictures of the worst clusters of one view (`where.ts` of the finish folder: drawn-only red, volume-only blue, both grey): png.sh <id|file.json> <scale> <view> [share] writes `$GEN/png/<id>-<scale>-<view>/*.png` (a file is named by its folder and its name) and prints the listing.
source "${0:A:h}/env.sh"
n="$1"; [[ -f "$1" ]] && { b="${1:t}"; n="${1:h:t}-${b%.json}"; }
o="$GEN/png/$n-$2-$3"; mkdir -p "$o"
timeout 300 zsh "$A/run.sh" F:where.ts "$1" "$2" "$3" "${4:-0.75}" "$o" 4 | cut -c1-600; ls "$o"
