#!/bin/zsh
# 🔁️ The proof chain again for people whose proof is not clean, inside the grant of its caller: reprove.sh <id>… drops `$GEN/proof/<id>.txt` unless it counts nine clean checks, then runs `prove.sh` on all of them (which skips a person proven for the digest of this moment).
source "${0:A:h}/env.sh"
for a in "$@"; do
  o="$GEN/proof/$a.txt"
  [[ -f "$o" ]] && (( $(grep -c -E '^gate exit 0 hard findings: 0|^scan exit 0|silhouette: OK|validate: 0 issues|sweep: 0 findings|^distance: .*largest [0-9]+%$|^check: exit 0 ✓|^matrix exit 0 .* 0 fail|^same file at the end: yes' "$o") < 9 )) && mv "$o" "$GEN/proof/$a.before-$(date +%H%M).old"
done
zsh "$D/prove.sh" "$@"
