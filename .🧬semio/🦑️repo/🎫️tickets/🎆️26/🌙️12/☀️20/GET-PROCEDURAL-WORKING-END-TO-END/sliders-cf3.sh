#!/bin/bash
# 🎚️ After pill-ten.sh on c-final3: rapid 5, 3D single 5, one own-zoom and one fit-button run; then checks.mjs. stops above 2.7 GB of swap.
cd "$(dirname "$0")" || exit 1
out=🗑️generated/graft site="${1:-🗑️generated/site-c-final3}"
run() {
  ./gate.sh || { echo "stopped before $*"; exit 3; }
  used=$(sysctl -n vm.swapusage | sed -E 's/.*used = ([0-9]+).*/\1/')
  echo "== $3 (swap $used MB, $(date +%H:%M))"; ./fallback-cases.sh "$site" "$1" "$2" "$4" "$out/$3.jsonl" | cut -c1-400
}
rm -f "$out"/cf3-*.jsonl
run 2d rapid cf3-2d-rapid 5
run 3d one cf3-3d-one 5
run 2d wheel cf3-2d-wheel 1
run 2d fitbutton cf3-2d-fit 1
node checks.mjs "$site" "$HOME/Documents/procedural.semio-tech.com" "$out/cf3-checks"
echo FINISHED
