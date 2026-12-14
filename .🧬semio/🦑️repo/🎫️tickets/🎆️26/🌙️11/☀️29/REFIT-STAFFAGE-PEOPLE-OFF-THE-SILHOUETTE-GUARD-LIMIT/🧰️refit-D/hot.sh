#!/bin/zsh
# ⏱️ `hot.ts` inside the grant of its caller: hot.sh <id> <scale> [subjects].
source "${0:A:h}/env.sh"
zsh "$A/run.sh" "$D/hot.ts" "$@" 2>&1 | tail -4 | cut -c1-600
