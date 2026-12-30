#!/bin/bash
# 🎚️ Slider matrix of the -56 copies, same criteria as sliders-7bc.sh; stops above 2.7 GB of swap.
cd "$(dirname "$0")" || exit 1
out=🗑️generated/graft
run() {
  used=$(sysctl -n vm.swapusage | sed -E 's/.*used = ([0-9]+).*/\1/')
  [ "$used" -lt 2700 ] || { echo "SWAP $used MB: stopped before $*"; exit 3; }
  echo "== $4 (swap $used MB, $(date +%H:%M))"; ./fallback-cases.sh "$1" "$2" "$3" "$5" "$out/$4.jsonl" | cut -c1-400
}
rm -f "$out"/s56-*.jsonl
for s in 7bc-b-56 c-56; do
  run 🗑️generated/site-$s 2d one s56-$s-2d-one 10
  run 🗑️generated/site-$s 2d rapid s56-$s-2d-rapid 5
  run 🗑️generated/site-$s 3d one s56-$s-3d-one 5
done
echo FINISHED
