#!/bin/zsh
# ↩️ Takes a landed candidate of this lane back when a proof on the live catalog fails: unland.sh <id>… writes `before/<id>.json` (the catalog file the candidate was converted from) over the catalog file, under a repo claim and only while the catalog file still is `landing/<id>.json` byte for byte; the candidate is kept as `landing/<id>.withdrawn.json` and `everyPose` of the silhouette fixture follows.
source "${0:A:h}/env.sh"
KEEP="${KEEP:-/private/tmp/claude-501/s/245221154057/scratchpad}"; mkdir -p "$KEEP/landed"
for a in "$@"; do
  f="$C/👤️humans/$a/🔣️.json"; l="$K/landing/$a.json"; b="$K/before/$a.json"
  cmp -s "$f" "$l" && [[ -f "$b" ]] || { echo "$a: the catalog file is not the landed candidate (or no before copy), nothing done"; continue }
  (cd "$R" && repo claim add "$f" --agent=fable-people-poses --note="fable-people-poses: a landed pose conversion failed a live proof and is taken back" --language=en > /dev/null 2>&1) || { echo "$a: claim refused"; continue }
  cp "$b" "$f.fable-people-poses.tmp" && mv "$f.fable-people-poses.tmp" "$f" && mv "$l" "$K/landing/$a.withdrawn.json" && printf '%s\t-\twithdrawn\n' "$a" >> "$KEEP/landed.tsv" && echo "$a taken back to $(shasum -a 256 < "$f" | cut -c1-16)" | tee -a "$G/proof/landed.txt"
  (cd "$R" && repo claim release "$f" --fixed --agent=fable-people-poses --language=en > /dev/null 2>&1)
done
python3 "$K/every-pose.py" "$S/🧫️fixtures/🧊️catalog-silhouette/🔣️.json" "$C/👤️humans"
