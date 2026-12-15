#!/bin/zsh
# 🔁️ Compares every landed copy `$KEEP/landed/<id>.json` with the live catalog file and lands it again where the replica set the file back to its base (`$KEEP/base/<id>.json`); a file that is neither is reported and left alone: verify.sh [<asset id>…] (without arguments every id of `landed.tsv`, the landings of this lane; the scratch folder is shared with other sessions). Prints id, live digest and state.
source "${0:A:h}/env.sh"; cd "$R"
sha() { shasum -a 256 < "$1" | cut -c1-16 }
ids=("$@"); (( ${#ids} )) || ids=(${(@fu)"$(cut -f1 "$L/landed.tsv")"})
for id in $ids; do
  f="$C/👤️humans/$id/🔣️.json"; l="$KEEP/landed/$id.json"
  if cmp -s "$f" "$l"; then echo "$id $(sha "$f") landed"
  elif cmp -s "$f" "$KEEP/base/$id.json"; then cp "$l" "$f.fable-walkers-balance.tmp" && mv "$f.fable-walkers-balance.tmp" "$f" && echo "$id $(sha "$f") set back by the replica, landed again"
  else echo "$id $(sha "$f") DIFFERS from the landed copy $(sha "$l") and from its base: another lane changed it, key it again"; fi
done
