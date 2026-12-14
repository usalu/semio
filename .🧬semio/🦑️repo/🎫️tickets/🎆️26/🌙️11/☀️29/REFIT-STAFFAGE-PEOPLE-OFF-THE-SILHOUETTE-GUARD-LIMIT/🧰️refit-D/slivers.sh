#!/bin/zsh
# 🪡️ `sliver.ts` for several files inside the grant of its caller: slivers.sh <scale> <id|file.json>… prints what it finds.
source "${0:A:h}/env.sh"
s="$1"; shift
for a in "$@"; do timeout 900 zsh "$A/run.sh" "$D/sliver.ts" "$a" "$s" 2>&1 | cut -c1-400; done
