#!/bin/zsh
# 🔁️ Rebuilds (incrementally, admitted through the capacity queue so the warden keeps it) and immediately publishes one component natively; retries when live-tree churn trips the freshness check; usage: ./hub-republish-d14.sh <component>
export SEMIO_CACHE_PLACEMENT=checkout
T=${0:A:h}; R=${T:h:h:h:h:h:h:h}; G=$T/🗑️generated
B=$(ls $R/.cache/b/t/m/bun/*/bun | head -1)
for i in 1 2 3 4 5 6; do
  HUB_CPU=2 repo capacity run --memory=${HUB_MEMORY:-3072} --cpu=2 -- "$T/hub-native.sh" $1 > $G/d14-rebuild-$1.txt 2>&1 || { echo "build rc=$?"; exit 1; }
  (cd $R && $B $T/publish-hub.ts $1) > $G/d14-publish-$1.txt 2>&1 && { echo "published $1 attempt=$i"; exit 0; }
  echo "attempt $i: $(tail -3 $G/d14-publish-$1.txt | cut -c1-200 | tr '\n' ' ')"
done
exit 1
