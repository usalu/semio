#!/bin/zsh
# 1️⃣ First measuring batch inside one grant: the guard of every pose of the three plants with slab leaves (`poses.sh before`), and where `wheelchair-user` comes near its limit (`where.ts`, with pictures).
source "${0:A:h}/env.sh"
mkdir -p "$GEN/where"
for q in "50 front" "50 plan" "100 front"; do zsh "$F/run.sh" where.ts wheelchair-user ${=q} 0.85 "$GEN/where" 3 > "$GEN/where/wheelchair-user-${q/ /-}.txt" 2>&1; done
zsh "$F/poses.sh" before agave hosta-clump date-palm
