#!/bin/zsh
# usage: accept.sh <origin> [journey-id…] — waits for the served page, then walks every journey in en and de into ../✅️acceptance.md.
kit="${0:A:h}"
cd /Users/ueli/Documents/semio
export PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright" SEMIO_LANGUAGE=en
origin=$1; shift
[[ -n $origin ]] || { print -u2 "usage: accept.sh <origin> [journey-id…]"; exit 2 }
until curl -sfo /dev/null --max-time 10 "$origin"; do sleep 2; done
only=()
(( $# )) && only=(--journey ${(j:,:)@})
repo "$kit/acceptance.mjs" --serve "$origin" $only
