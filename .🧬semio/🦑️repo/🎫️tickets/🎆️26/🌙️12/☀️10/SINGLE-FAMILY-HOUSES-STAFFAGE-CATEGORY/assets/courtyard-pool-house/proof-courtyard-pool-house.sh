#!/bin/sh
# 🧾 Runs the full proof of the candidate until it ends with a verdict (the host warden may end it under load): `proof-courtyard-pool-house.sh`, log in `perfection/🗑️generated/courtyard-pool-house/proof.log`.
cd "$(dirname "$0")" || exit 1
HERE=$(pwd); P="$HERE/../../perfection"; L="$P/🗑️generated/courtyard-pool-house/proof.log"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$HERE/../../../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE" || exit 1
n=0
until grep -qE "VALID file" "$L" 2>/dev/null || [ $n -ge 12 ]; do n=$((n + 1)); sh "$P/run.sh" "$BUN" r3-validate.ts --file "$HERE/🔣️.json" --volumes > "$L" 2>&1; sleep 3; done
