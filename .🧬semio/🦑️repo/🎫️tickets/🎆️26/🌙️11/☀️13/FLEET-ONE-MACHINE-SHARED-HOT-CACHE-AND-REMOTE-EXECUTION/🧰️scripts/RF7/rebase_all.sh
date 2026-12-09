#!/bin/zsh
# 🔁 rebases the RF7 stages one after another onto the simulated pre-landing state of queue.sim
cd ${0:A:h}
S=/Users/ueli/semio-wave-sp
for x in "FX2b 1207/FX2/b" "FX2c 1207/FX2/c" "TH3a 1207/TH3/a" "RB5a 1207/RB5/a" "SC2s1b 1204/SC2/s1"; do
  set -- $x; echo "== $1"
  python3 rebase_tip.py queue.sim $1 $S/$2 --apply 2>&1 | tail -8 | cut -c1-400
done
echo done
