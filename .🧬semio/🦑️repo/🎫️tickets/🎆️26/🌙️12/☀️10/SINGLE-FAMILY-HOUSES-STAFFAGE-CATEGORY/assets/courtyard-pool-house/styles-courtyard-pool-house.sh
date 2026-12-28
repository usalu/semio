#!/bin/sh
# 🎭 Makes the five style renditions of the published house again, one kit after the other: `styles-courtyard-pool-house.sh [style…]`, log in `perfection/🗑️generated/courtyard-pool-house/styles.log`.
cd "$(dirname "$0")" || exit 1
HERE=$(pwd); P="$HERE/../../perfection"; L="$P/🗑️generated/courtyard-pool-house/styles.log"
T2="$HERE/../../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
: > "$L"
for style in ${@:-futuristic goofy aquarell retro manga}; do
  echo "== $style" >> "$L"
  cd "$T2/🧰️$style" || exit 1
  if [ "$style" = manga ]; then sh "$P/run.sh" python3 author.py "🏠️houses/courtyard-pool-house" >> "$L" 2>&1; else sh "$P/run.sh" python3 courtyard-pool-house.py >> "$L" 2>&1; fi
  echo "== $style ended $?" >> "$L"
done
echo "== all done" >> "$L"
