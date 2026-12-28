#!/bin/zsh
# usage: speed.sh <origin> [--sizes 100,1000] [--software] [--headed] — measures the served Draw editor into ../⏱️speed.md.
kit="${0:A:h}"
cd /Users/ueli/Documents/semio
export PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright" SEMIO_LANGUAGE=en
origin=$1; shift
[[ -n $origin ]] || { print -u2 "usage: speed.sh <origin> [--sizes 100,1000] [--software] [--headed]"; exit 2 }
curl -sfo /dev/null --max-time 10 "$origin" || { print -u2 "speed.sh: $origin does not answer"; exit 1 }
repo "$kit/speed.mjs" --serve "$origin" "$@"
