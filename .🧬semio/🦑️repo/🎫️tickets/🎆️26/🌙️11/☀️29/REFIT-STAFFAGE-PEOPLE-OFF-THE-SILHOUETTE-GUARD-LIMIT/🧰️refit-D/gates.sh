#!/bin/zsh
# 🚧️ The gate over every subject (`MR/gate.ts --soft`: poses, clip instants, transitions, with the reported group tier listed) of catalog files or trial copies, one after the other inside the grant of its caller: gates.sh <id | file.json>… writes `$GEN/gate/<id>.txt` headed by the digest of the file and prints its last line and its group-drift count.
source "${0:A:h}/env.sh"
mkdir -p "$GEN/gate"
for a in "$@"; do
  n="${${a:t}%.json}"; f="$a"; [[ "$a" == *.json ]] || f="$(ls "$C"/*/"$a"/🔣️.json)"
  { echo "sha-256 $(shasum -a 256 < "$f" | cut -c1-16)"; (cd "$T" && timeout 1500 "$B" "$M/gate.ts" "$a" --soft 2>&1) } > "$GEN/gate/$n.txt"
  echo "$n: $(tail -1 "$GEN/gate/$n.txt" | cut -c1-200); group-drift lines $(grep -c group-drift "$GEN/gate/$n.txt")"
done
