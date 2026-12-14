#!/bin/zsh
# 🛬️ The write of trial copies, inside the grant of its caller: land.sh <id>… calls `land.sh` of lane D per person (it refuses unless gate, guard, `validateAsset`, sweep, the 75 % share and the check CLI hold on the copy and the catalog file still is the base of the copy), then `prove.sh` of lane D on the written files (gate, scan, guard, share, check CLI, matrix, same file at the end) and the residuals of the written files on the grids 9, 17, 33 and fine.
source "${0:A:h}/env.sh"
DG="${A:h}/🗑️generated/D"; mkdir -p "$GEN/landed"
for a in "$@"; do zsh "$D/land.sh" "$a" 2>&1 | cut -c1-400 | tee -a "$GEN/landed/log.txt"; done
zsh "$D/prove.sh" "$@" 2>&1 | cut -c1-300 | tee -a "$GEN/landed/log.txt"
for a in "$@"; do cp "$DG/proof/$a.txt" "$GEN/landed/proof-$a.txt"; zsh "$A/run.sh" "$G/scan.ts" "$(ls "$C"/*/"$a"/🔣️.json)" 9 17 33 fine 2>&1 | cut -c1-300 > "$GEN/landed/residual-$a.txt"; echo "$a: residual lines not clean $(grep -c ' [1-9][0-9]*/' "$GEN/landed/residual-$a.txt")" | tee -a "$GEN/landed/log.txt"; done
