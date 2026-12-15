#!/bin/zsh
# 🛬️ Writes the proven candidate `landing/<id>.json` over the catalog file of each person (temp file, rename) under a repo claim of lane fable-people-poses (a refused claim skips the person): the candidate is written only while the catalog file still equals `before/<id>.json`, the file it was converted from; when another lane changed the catalog file meanwhile (clip keys, geometry of lane fable-people-valid) nothing is written and the person is converted again from the file of that moment: land.sh <id>…
source "${0:A:h}/env.sh"
KEEP="${KEEP:-/private/tmp/claude-501/s/245221154057/scratchpad}"; mkdir -p "$KEEP/landed"
for a in "$@"; do
  f="$C/👤️humans/$a/🔣️.json"; l="$K/landing/$a.json"; b="$K/before/$a.json"
  cmp -s "$f" "$l" && { echo "$a: already landed"; continue }
  (cd "$R" && repo claim add "$f" --agent=fable-people-poses --note="fable-people-poses: flat shapes of body parts become body shapes so every pose passes the silhouette gate" --language=en > /dev/null 2>&1) || { echo "$a: claim refused, not written"; continue }
  cmp -s "$f" "$b" || { (cd "$R" && repo claim release "$f" --agent=fable-people-poses --language=en > /dev/null 2>&1); echo "$a: the catalog file is no longer the one the candidate was converted from, not written (convert again: REDO=1 prove.sh $a)"; continue }
  cp "$l" "$f.fable-people-poses.tmp"
  mv "$f.fable-people-poses.tmp" "$f" && cp "$l" "$KEEP/landed/$a.json" && printf '%s\t%s\t%s\n' "$a" "$(shasum -a 256 < "$b" | cut -c1-16)" "$(shasum -a 256 < "$l" | cut -c1-16)" >> "$KEEP/landed.tsv" && echo "$a landed $(shasum -a 256 < "$b" | cut -c1-16) -> $(shasum -a 256 < "$f" | cut -c1-16)"
  (cd "$R" && repo claim release "$f" --fixed --agent=fable-people-poses --language=en > /dev/null 2>&1)
done
