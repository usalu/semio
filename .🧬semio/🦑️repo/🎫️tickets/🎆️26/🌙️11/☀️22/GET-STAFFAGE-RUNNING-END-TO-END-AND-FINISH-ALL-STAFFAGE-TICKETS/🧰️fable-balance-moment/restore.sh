#!/bin/zsh
# 🛟️ Puts back what a stale replica write took: restore.sh [--write] compares every live catalog file with its landed digest in ./landed.tsv; a file that differs and is byte-identical to `git show HEAD:` (a plain revert) is copied back from the kept candidate ../🗑️generated/fable-balance-moment/landed/<asset>.json, a file that differs otherwise carries another lane's edit and is only reported (rebase it with ./relanding.sh). No grant needed.
source "${0:A:h}/env.sh"; cd "$R"
while read -r id want how clip; do
  f=$(ls "$C"/*/$id/🔣️.json); have=$(shasum -a 256 < "$f" | cut -c1-16)
  [[ "$have" == "$want" ]] && { echo "ok $id $have"; continue }
  if [[ "$(git show "HEAD:${f#$R/}" | shasum -a 256 | cut -c1-16)" == "$have" && "$(shasum -a 256 < "$G/landed/$id.json" | cut -c1-16)" == "$want" ]]; then
    [[ "$1" == --write ]] && cp "$G/landed/$id.json" "$f" && echo "restored $id $want" || echo "reverted $id (is $have, landed $want): run with --write"
  else echo "changed by another edit $id (is $have, landed $want): rebase"; fi
done < "$L/landed.tsv"
