#!/bin/zsh
# ♻️ Lands again what another writer took back (the shared worktree resolves concurrent writes last-writer-wins): relanding.sh compares every landed catalog file with the digest in ./landed.tsv (asset, digest, how it is landed: `walk <clip>` or `fix`), lands the ones that differ again and prints what it did. Inside the worker grant.
source "${0:A:h}/env.sh"; cd "$R"
while read -r id want how clip; do
  f=$(ls "$C"/*/$id/🔣️.json); have=$(shasum -a 256 < "$f" | cut -c1-16)
  [[ "$have" == "$want" ]] && continue
  echo "== $id is $have, landed was $want"
  if [[ "$how" == walk ]]; then zsh "$L/walks.sh" $id:$clip | grep -v "^==" | cut -c1-200; else zsh "$L/objects.sh" $id | grep -v "^==" | cut -c1-200; fi
done < "$L/landed.tsv"
