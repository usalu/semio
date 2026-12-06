#!/bin/sh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
for s in 🧱️din4108 🌬️din16798 ⚡️din18599 📇️iso16757 🏭️vdi3805; do
  sh "$T/run-norm-case.sh" quick oracle $s 🔮️cross-checks cc-$s
done
sh "$T/run-norm-case.sh" quick oracle 🌬️din16798 🌡️indoor-comfort cc-indoor
echo done > "$T/🗑️generated/cc-all.done"
