#!/bin/zsh
# 🛬️ The write of a trial copy that changes clips only, for an asset that was never refit to 75 % of the silhouette distance limit (`land.sh` of lane D refuses those; the keyers prove that nothing but the named clips and key poses differs from the base, so the share of the limit is the one the catalog file has): land-clip.sh <id>… refuses unless the last line of the person in `$GEN/trial.txt` is clean (gate, guard OK, `validateAsset`, sweep, residuals of the changed clip, check CLI on the copy, styles), the checks are newer than the copy and the catalog file still is the base of the copy; then it copies the trial copy over the catalog file (backup in `$GEN/backup`) and adds a line to `$GEN/landed/log.txt`.
source "${0:A:h}/env.sh"
mkdir -p "$GEN/landed" "$GEN/backup"
for a in "$@"; do
  f="$(ls "$C"/*/"$a"/🔣️.json)"; t="$GEN/try/$a.json"; line="$(grep "^$a: " "$GEN/trial.txt" | tail -1)"
  [[ "$line" == *"hard findings: 0"*"silhouette: OK"*"validate: 0 issues"*"sweep: 0 findings"*"residual lines not clean 0"*"check ✓"* ]] || { echo "$a: trial not clean, nothing written"; continue; }
  [[ "$(echo "$line" | grep -o '[0-9]* problems' | sort -u | tr '\n' ' ')" == "0 problems " || "$line" == *"not a person"* ]] || { echo "$a: a style rendition has problems, nothing written"; continue; }
  [[ "$GEN/trial/$a.txt" -nt "$t" ]] || { echo "$a: the checks are older than the copy, nothing written"; continue; }
  now="$(shasum -a 256 < "$f" | cut -c1-16)"
  [[ "$now" == "$(cat "$GEN/try/$a.base")" ]] || { echo "$a: the catalog file changed since the trial copy was made, nothing written"; continue; }
  [[ -f "$GEN/backup/$a.json" ]] || cp "$f" "$GEN/backup/$a.json"
  cat "$t" > "$f"
  echo "$a: written $now -> $(shasum -a 256 < "$f" | cut -c1-16), $(wc -c < "$f" | tr -d ' ') bytes, $(date +%F\ %H:%M), clips only; share of the distance limit as before: $(python3 "$D/margins.py" "${A:h}/🗑️generated/D/try/m-$a" 2>/dev/null | head -1 | cut -c1-120)" | tee -a "$GEN/landed/log.txt"
done
