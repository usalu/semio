#!/bin/bash
# 🎚️ Slider matrix of 1227 evening: graft -b against the published folder (read only), interleaved; stops above 2.7 GB of swap.
cd "$(dirname "$0")" || exit 1
new=🗑️generated/site-7bc-b c="$HOME/Documents/procedural.semio-tech.com" out=🗑️generated/graft
run() {
  used=$(sysctl -n vm.swapusage | sed -E 's/.*used = ([0-9]+).*/\1/')
  [ "$used" -lt 2700 ] || { echo "SWAP $used MB: stopped before $*"; exit 3; }
  echo "== $5 (swap $used MB, $(date +%H:%M))"; ./fallback-cases.sh "$1" "$2" "$3" "$4" "$out/$5.jsonl" | cut -c1-400
}
rm -f "$out"/s7-*.jsonl
run "$new" 2d one 10 s7-new-2d-one
run "$c" 2d one 5 s7-c-2d-one
run "$new" 2d rapid 5 s7-new-2d-rapid
run "$new" 3d one 10 s7-new-3d-one
run "$c" 3d one 3 s7-c-3d-one
echo FINISHED
