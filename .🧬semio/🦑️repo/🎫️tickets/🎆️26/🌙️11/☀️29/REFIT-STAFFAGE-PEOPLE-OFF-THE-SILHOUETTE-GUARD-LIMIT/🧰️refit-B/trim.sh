#!/bin/zsh
# ✂️ `trim.ts` for the strokes of a list, inside the grant of its caller: trim.sh <file> runs it per line `<id> <scale>:<view>:<stroke id>…` and logs to `$GEN/trim.txt`.
source "${0:A:h}/env.sh"
grep -v '^#' "$FB/$1" | while read -r a specs; do [[ -n "$a" ]] && zsh "$FB/run.sh" trim.ts "$a" ${=specs} 2>&1 | cut -c1-200 | tee -a "$GEN/trim.txt"; done
