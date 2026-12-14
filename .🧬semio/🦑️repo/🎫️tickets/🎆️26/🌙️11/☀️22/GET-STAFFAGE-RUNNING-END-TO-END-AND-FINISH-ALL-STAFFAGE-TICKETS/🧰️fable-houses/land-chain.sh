#!/bin/sh
# 🚉 Lands the silhouette fixes of the six houses in one capacity grant: `repo capacity run --memory=2000 --language=en -- sh land-chain.sh [slug ...]` copies the recovered author script (and `areas.json` of hillside-badminton-house) into the house ticket, regenerates the candidate and compares its sha256 with the landing copy, then runs per house, each stage only if the one before passed: the full proof with the volume rules, the silhouette gates on the candidate, `publish.ts` (only while the live file still equals the before copy or already the landing copy), the check CLI on the catalog asset (realistic file and renditions) and `measure.ts` on the catalog.
ROOT="$(cd "$(dirname "$0")/../../../../../../../.." && pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
H="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
V="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
M="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/measure.ts"
S="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage"
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
failed=0
for h in ${@:-twin-cantilever-house garden-veranda-house street-court-house courtyard-pool-house hillside-badminton-house corner-football-house}; do
  A="$H/assets/$h"; C="$A/🔣️.json"; LIVE="$S/🗂️catalog/🏠️houses/$h/🔣️.json"; LAND="$HERE/landing/🏠️houses/$h/🔣️.json"
  echo "== restore $h"
  cp "$HERE/$h/"* "$A/" && (cd "$A" && python3 "author-$h.py" > /dev/null) && cmp -s "$C" "$LAND" || { echo "STOP generate $h"; failed=1; continue; }
  cmp -s "$LIVE" "$HERE/before/🏠️houses/$h/🔣️.json" || cmp -s "$LIVE" "$LAND" || { echo "STOP $h: the live file is neither the before nor the landing copy"; failed=1; continue; }
  echo "== proof $h"; (cd "$V" && "$BUN" r3-validate.ts --file "$C" --volumes 2>&1 | tail -3 | cut -c1-400) | tee /dev/stderr | grep -q "^VALID file/$h .*schema 0, validateAsset 0, checkVolumes 0" || { echo "STOP proof $h"; failed=1; continue; }
  echo "== silhouette $h"; "$BUN" "$HERE/measure-asset-file.ts" "$C" 2>&1 | cut -c1-300 | tee /dev/stderr | grep -q "FAIL\|rror" && { echo "STOP silhouette $h"; failed=1; continue; }
  echo "== publish $h"; (cd "$H" && "$BUN" publish.ts "$h" 2>&1 | tail -3 | cut -c1-300) | tee /dev/stderr | grep -q "^published $h" || { echo "STOP publish $h"; failed=1; continue; }
  echo "== check $h"; "$BUN" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$h" 2>&1 | cut -c1-300 | tee /dev/stderr | grep -q "✓ $h (1/1)" || { echo "STOP check $h"; failed=1; continue; }
  echo "== catalog silhouette $h"; "$BUN" "$M" "$h" 2>&1 | cut -c1-300 | tee /dev/stderr | grep -q "FAIL\|rror" && { echo "STOP catalog silhouette $h"; failed=1; continue; }
  cmp -s "$C" "$LIVE" || { echo "STOP $h: published file differs from the candidate"; failed=1; continue; }
  echo "DONE $h $(shasum -a 256 "$LIVE" | cut -c1-12)"
done
exit $failed
