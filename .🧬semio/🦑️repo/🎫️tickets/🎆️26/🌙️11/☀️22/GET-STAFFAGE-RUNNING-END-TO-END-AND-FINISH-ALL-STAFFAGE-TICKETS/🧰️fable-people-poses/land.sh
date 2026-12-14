#!/bin/zsh
# 🛬️ Writes the proven candidate `landing/<id>.json` over the catalog file of each person (temp file, rename) under a repo claim of lane fable-people-poses (a refused claim skips the person): when the catalog file still equals `before/<id>.json` the candidate is written as it is; when another lane changed the catalog file meanwhile (clip keys), its changes and the candidate's are merged line by line (`diff3`), and the merge is written only when it has no conflict, holds the drawings, volumes and poses of the candidate and everything else of the catalog file of this moment (`merged.py`); the merge is kept as `landing/<id>.json`: land.sh <id>…
source "${0:A:h}/env.sh"
for a in "$@"; do
  f="$C/👤️humans/$a/🔣️.json"; l="$K/landing/$a.json"; b="$K/before/$a.json"
  cmp -s "$f" "$l" && { echo "$a: already landed"; continue }
  (cd "$R" && repo claim add "$f" --agent=fable-people-poses --note="fable-people-poses: flat shapes of body parts become body shapes so every pose passes the silhouette gate" --language=en > /dev/null 2>&1) || { echo "$a: claim refused, not written"; continue }
  if cmp -s "$f" "$b"; then cp "$l" "$f.fable-people-poses.tmp"
  else
    cp "$f" "$G/live-$a.json"
    diff3 -m "$l" "$b" "$G/live-$a.json" > "$f.fable-people-poses.tmp" && python3 "$K/merged.py" "$f.fable-people-poses.tmp" "$l" "$G/live-$a.json" && cmp -s "$f" "$G/live-$a.json" || { rm -f "$f.fable-people-poses.tmp"; echo "$a: the catalog file changed and does not merge, not written"; continue }
    cp "$f.fable-people-poses.tmp" "$l"; echo "$a: merged with the changes of another lane"
  fi
  mv "$f.fable-people-poses.tmp" "$f" && echo "$a landed $(shasum -a 256 < "$b" | cut -c1-16) -> $(shasum -a 256 < "$f" | cut -c1-16)"
  (cd "$R" && repo claim release "$f" --fixed --agent=fable-people-poses --language=en > /dev/null 2>&1)
done
