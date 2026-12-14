#!/bin/zsh
# 🎹️ One keyer inside the grant of its caller: key.sh <id> runs `<id>.ts`, or `walker.ts <id>` for a person of the heel-to-toe family, on the catalog file of the person and writes the trial copy `$GEN/try/<id>.json` with the digest of its base in `$GEN/try/<id>.base`.
source "${0:A:h}/env.sh"
mkdir -p "$GEN/try"; a="$1"; f="$(ls "$C"/*/"$a"/🔣️.json)"
if [[ -f "$G/$a.ts" ]]; then zsh "$A/run.sh" "$G/$a.ts" "$f" "$GEN/try/$a.json" 2>&1 | cut -c1-700; else zsh "$A/run.sh" "$G/walker.ts" "$a" "$f" "$GEN/try/$a.json" 2>&1 | cut -c1-700; fi
