#!/bin/sh
# 🔁️ Retries the labelled pipeline every 60 s; after an unfittable refusal the next build requests the reported host ceiling minus 50 MB.
cd /Users/ueli/Documents/semio
R=${1:?label}; T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"; G="$T/🗑️generated"; MEM=${2:-2700}
for i in $(seq 1 200); do
  rm -f "$G/e2e-$R.status" "$G/granted-$R.status"
  MEM=$MEM sh "$T/pipeline-31.sh" $R >> "$G/pipeline-$R.out" 2>&1
  grep -aq "built, described and materialized" "$G"/draw-native-component-r*-$R.log 2>/dev/null && { echo "pipeline ran past build (attempt $i, MEM $MEM)" >> "$G/pipeline-$R.loop"; break; }
  c=$(grep -ahoE "could give out only [0-9]+ MB" "$G"/retry-r*-$R.out | tail -1 | grep -oE "[0-9]+")
  [ -n "$c" ] && [ $((c-50)) -ge 1400 ] && MEM=$((c-50))
  echo "attempt $i build refused, next MEM $MEM $(date +%T)" >> "$G/pipeline-$R.loop"; rm -f "$G"/retry-r*-$R.out; sleep 60
done
echo loop-end >> "$G/pipeline-$R.loop"
