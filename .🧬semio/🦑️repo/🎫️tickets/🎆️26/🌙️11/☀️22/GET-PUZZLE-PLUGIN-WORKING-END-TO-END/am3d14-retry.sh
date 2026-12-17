#!/usr/bin/env bash
T=$(cd "$(dirname "$0")" && pwd); G="$T/🗑️generated"
M="✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml"
n=${1:-80}
for target in "--test editor-original-emission -- --nocapture" "--test editor-budgets world_relocate_on_nakagin -- --nocapture"; do
  for try in $(seq 1 12); do
    log="$G/am3d14-$n.log"
    "$T/am3d14-persist.sh" "$log" 2500 --manifest-path "$M" $target
    if grep -aq "could not compile\|^error\[E" "$log"; then sleep 600; n=$((n+1)); else break; fi
  done
  n=$((n+1))
done
