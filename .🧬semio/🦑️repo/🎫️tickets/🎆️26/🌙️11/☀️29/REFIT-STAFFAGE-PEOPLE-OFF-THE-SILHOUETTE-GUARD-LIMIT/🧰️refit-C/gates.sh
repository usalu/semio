#!/bin/zsh
# 🚧️ The gate over every subject (`MR/gate.ts --soft`: poses, clip instants, transitions) of catalog files, one after the other inside the grant of its caller: gates.sh <id>… writes `$GEN/gate/<id>.txt` and prints the last line of each.
source "${0:A:h}/env.sh"
mkdir -p "$GEN/gate"
for a in "$@"; do
  (cd "$T" && timeout 1500 "$B" "$M/gate.ts" "$a" --soft > "$GEN/gate/$a.txt" 2>&1)
  echo "$a: $(tail -1 "$GEN/gate/$a.txt" | cut -c1-200)"
done
