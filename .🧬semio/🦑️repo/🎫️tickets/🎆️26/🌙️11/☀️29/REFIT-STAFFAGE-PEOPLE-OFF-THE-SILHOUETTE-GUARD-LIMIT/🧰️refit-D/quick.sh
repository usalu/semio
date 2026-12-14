#!/bin/zsh
# ⚡️ A fast round without the full gate: quick.sh <id> [scales for clusters] [scales for drift] applies `ops/<id>.json` to the catalog file into `$GEN/quick/<id>.json`, prints guard, `validateAsset` and sweep with the views whose IoU fell against the catalog file as `$GEN/disk` measured it (`iou.py`), the clusters above 75 % of the limit of the first scales, and the bones the group tier reports at the second scales (`drift.ts`, `all` for every scale).
source "${0:A:h}/env.sh"
a="$1"; mkdir -p "$GEN/quick/m-$a"; t="$GEN/quick/$a.json"; rm -f "$t"
zsh "$A/run.sh" "$D/refit.ts" "$a" --ops "$D/ops/$a.json" --out "$t" 2>&1 | grep -E "REFUSED|rror|unchanged" | cut -c1-400
[[ -s "$t" ]] || { echo "$a: no copy"; exit 1; }
(cd "$S/📦️packages/🟦️typescript" && timeout 900 "$B" "$M/measure.ts" "$t") 2>&1 | tee "$GEN/quick/m-$a/guard-$a.txt" | grep -vE "^Run " | cut -c1-300
python3 "$D/margins.py" "$GEN/quick/m-$a" | head -1; python3 "$D/iou.py" "$GEN/disk" "$GEN/quick/m-$a" "$a" | head -3
[[ -n "$2" ]] && zsh "$D/tight.sh" "$t" "$2"
[[ -n "$3" ]] && (cd "$T" && timeout 1500 "$B" "$D/drift.ts" "$t" ${${3:#all}:+--scales} ${${3:#all}:+${3// /,}} 2>&1 | grep -v "^      \(elevation\|front\|plan\):" | cut -c1-330)
