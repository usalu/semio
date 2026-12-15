#!/bin/zsh
# 🛬️ Lands the proven candidate `$KEEP/cand/<id>.json` on the catalog file under a repo claim of the lane: land.sh <asset id>…. It is written (temp file, rename) only while the catalog file still equals `$KEEP/base/<id>.json`, the file the candidate was keyed from, or the copy landed before (`$KEEP/landed/<id>.json`, a re-landing of a better candidate); otherwise nothing is written and the person is keyed again from the file of that moment (key.sh). The landed copy stays in `$KEEP/landed/` and one line goes to `$KEEP/landed.tsv` and `landed.tsv` here (id, base digest, landed digest).
source "${0:A:h}/env.sh"; cd "$R"
mkdir -p "$KEEP/landed"
sha() { shasum -a 256 < "$1" | cut -c1-16 }
for id in "$@"; do
  f="$C/👤️humans/$id/🔣️.json"; c="$KEEP/cand/$id.json"
  cmp -s "$f" "$c" && { echo "$id: already landed $(sha "$f")"; cp "$c" "$KEEP/landed/$id.json"; continue }
  repo claim add "$f" --agent=fable-walkers-balance --note="fable-walkers-balance: anatomical foot patches and re-keyed gait so the walk passes the moment rule" --language=en > /dev/null 2>&1 || { echo "$id: claim refused, not written"; continue }
  if cmp -s "$f" "$KEEP/base/$id.json" || { [[ -f "$KEEP/landed/$id.json" ]] && cmp -s "$f" "$KEEP/landed/$id.json" }; then
    cp "$c" "$f.fable-walkers-balance.tmp" && mv "$f.fable-walkers-balance.tmp" "$f" && cp "$c" "$KEEP/landed/$id.json" && printf '%s\t%s\t%s\n' "$id" "$(sha "$KEEP/base/$id.json")" "$(sha "$c")" | tee -a "$KEEP/landed.tsv" >> "$L/landed.tsv" && echo "$id landed $(sha "$KEEP/base/$id.json") -> $(sha "$f")"
  else echo "$id: the catalog file is neither the base nor the landed copy ($(sha "$f")), not written: key it again"; fi
done
