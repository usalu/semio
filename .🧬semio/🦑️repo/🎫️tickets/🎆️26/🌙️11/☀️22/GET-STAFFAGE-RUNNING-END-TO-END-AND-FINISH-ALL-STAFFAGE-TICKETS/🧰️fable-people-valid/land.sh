#!/bin/zsh
# 🛬 Lands proven candidates of people in the catalog: land.sh <id>… takes, per person, the line of `fix.sh` in `$G/proof/summary.txt` and lands `$G/cand/<id>.json` only when that line proves it (validation exit 0 with no issue and VALID, check CLI exit 0 with a `✓` and no `✗`, silhouette guard exit 0) and the catalog file still has the digest the candidate was made from. It holds a claim on the file from just before the write until just after it (`repo claim add`, `repo claim release --fixed`), writes through a temporary file beside it and notes `id before-digest after-digest time` in `landed.txt`. Prints LANDED, STALE (the catalog file changed: run fix.sh again), UNPROVEN or REFUSED (another lane holds the file: try again later) per person.
source "${0:A:h}/env.sh"
for a in "$@"; do
  f="$C/👤️humans/$a/🔣️.json"; c="$G/cand/$a.json"
  line=$(grep "^$a " "$G/proof/summary.txt" | tail -1)
  if [[ "$line" != *" validate 0: 0 issue(s) VALID "* || "$line" != *" check 0 (1 ✓ 0 ✗)"* || "$line" != *" guard 0 "* || ! -f "$c" || "$(cat "$G/proof/$a.proved" 2> /dev/null)" != "$(shasum -a 256 < "$c" | cut -c1-16)" ]]; then echo "UNPROVEN $a: $line"; continue; fi
  before=$(echo "$line" | cut -d' ' -f2)
  [[ "$(shasum -a 256 < "$f" | cut -c1-16)" == "$before" ]] || { echo "STALE $a"; continue }
  if cmp -s "$f" "$c"; then echo "SAME $a"; continue; fi
  (cd "$R" && repo claim add "$f" --agent=fable-people-valid --note="fable-people-valid: joins, pens and load paths of $a" --language=en > /dev/null 2>&1) || { echo "REFUSED $a"; continue }
  if [[ "$(shasum -a 256 < "$f" | cut -c1-16)" == "$before" ]]; then
    cp "$c" "$f.fable-people-valid.tmp" && mv "$f.fable-people-valid.tmp" "$f"
    echo "$a $before $(shasum -a 256 < "$f" | cut -c1-16) $(date +%Y-%m-%dT%H:%M:%S)" >> "$K/landed.txt"
    echo "LANDED $a"
    (cd "$R" && repo claim release "$f" --fixed --agent=fable-people-valid --language=en > /dev/null 2>&1)
  else
    echo "STALE $a"
    (cd "$R" && repo claim release "$f" --agent=fable-people-valid --language=en > /dev/null 2>&1)
  fi
done
