#!/bin/zsh
# 🛟️ Guards the landed candidates against a replica that sets catalog files back: keep.sh [<id>…] (no id: every landed person) compares the digest of each catalog file with the digest landed for it (`$KEEP/landed.tsv`: id, digest of the file the candidate was converted from, digest landed; the candidates themselves in `$KEEP/landed/`, outside the replicated tree). Equal: nothing to do. Equal to the file the candidate was converted from: the file was set back, the candidate is written again under a repo claim (`RE-LANDED`). Anything else: another lane changed the file, it is left alone and the person is converted again from it (`REBASE`). The copies in `landing/` are refreshed from the store.
source "${0:A:h}/env.sh"
KEEP="${KEEP:-/private/tmp/claude-501/s/245221154057/scratchpad}"
[[ -f "$KEEP/landed.tsv" ]] || exit 0
(( $# )) || set -- $(cut -f1 "$KEEP/landed.tsv" | sort -u)
for a in "$@"; do
  rec="$(grep "^$a	" "$KEEP/landed.tsv" | tail -1)"; [[ -n "$rec" && "$rec" != *"	withdrawn" ]] || continue
  base="$(echo "$rec" | cut -f2)"; landed="$(echo "$rec" | cut -f3)"; f="$C/👤️humans/$a/🔣️.json"; now="$(shasum -a 256 < "$f" | cut -c1-16)"
  [[ "$(shasum -a 256 < "$KEEP/landed/$a.json" | cut -c1-16)" == "$landed" ]] || { echo "$a STORE BROKEN"; continue }
  if [[ "$now" == "$landed" ]]; then cmp -s "$KEEP/landed/$a.json" "$K/landing/$a.json" || cp "$KEEP/landed/$a.json" "$K/landing/$a.json"; [[ "${QUIET:-}" == 1 ]] || echo "$a ok $now"
  elif [[ "$now" == "$base" ]]; then
    (cd "$R" && repo claim add "$f" --agent=fable-people-poses --note="fable-people-poses: the replica set the landed pose conversion back, it is written again" --language=en > /dev/null 2>&1) || { echo "$a set back to $base, claim refused"; continue }
    cp "$KEEP/landed/$a.json" "$f.fable-people-poses.tmp" && mv "$f.fable-people-poses.tmp" "$f" && cp "$KEEP/landed/$a.json" "$K/landing/$a.json" && echo "$a RE-LANDED $base -> $landed $(date +%H:%M)" | tee -a "$KEEP/relanded.txt"
    (cd "$R" && repo claim release "$f" --fixed --agent=fable-people-poses --language=en > /dev/null 2>&1)
  else echo "$a REBASE: the catalog file is $now, neither the landed $landed nor its base $base"
  fi
done
