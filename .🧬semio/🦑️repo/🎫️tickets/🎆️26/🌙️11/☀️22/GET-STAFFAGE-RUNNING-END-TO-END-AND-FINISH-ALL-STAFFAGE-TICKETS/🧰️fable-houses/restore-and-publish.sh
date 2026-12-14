#!/bin/sh
# ♻️ Puts the silhouette fixes of the six houses back and publishes them, each stage only if the one before passed: `restore-and-publish.sh [slug ...]` copies the recovered author script (and `areas.json` of hillside-badminton-house) from this folder into the house ticket, regenerates the candidate, compares its sha256 with the file published on 2026-12-13, waits to see that the replica keeps the files, then runs the full proof with the volume rules, the silhouette gates on the candidate, `publish.ts`, the check CLI on the catalog asset (realistic file and renditions) and `measure.ts` on the catalog.
ROOT="$(cd "$(dirname "$0")/../../../../../../../.." && pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
H="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
V="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
M="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/measure.ts"
S="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage"
gate() { memory="$1"; shift; repo capacity run --memory="$memory" --language=en -- repo tools exec bun -- "$@" 2>&1 | grep -v "^\[capacity\]\|^Run \|^Waiting\|^Queued\|^\[tools\]"; }
sha() { shasum -a 256 "$1" | cut -c1-12; }
expected() { case "$1" in corner-football-house) echo 72117c3dfb7b;; twin-cantilever-house) echo 1bacf8990dbf;; garden-veranda-house) echo 686d0ac65fef;; courtyard-pool-house) echo 219f7eaef8b3;; hillside-badminton-house) echo 6e59c4b0f03b;; street-court-house) echo e5df2bf3c954;; esac; }
for h in ${@:-corner-football-house twin-cantilever-house garden-veranda-house courtyard-pool-house hillside-badminton-house street-court-house}; do
  A="$H/assets/$h"; C="$A/🔣️.json"
  echo "== restore $h"
  cp "$HERE/$h/"* "$A/" && (cd "$A" && python3 "author-$h.py" > /dev/null) || { echo "STOP generate $h"; exit 1; }
  [ "$(sha "$C")" = "$(expected "$h")" ] || { echo "STOP $h: candidate $(sha "$C") is not $(expected "$h")"; exit 1; }
  sleep 45
  [ "$(sha "$C")" = "$(expected "$h")" ] && cmp -s "$HERE/$h/author-$h.py" "$A/author-$h.py" || { echo "STOP $h: the replica put the old files back (see .cache/f/lost), nothing published"; exit 1; }
  echo "== proof $h"; (cd "$V" && gate 1500 r3-validate.ts --file "$C" --volumes | tail -3 | cut -c1-400) | tee /dev/stderr | grep -q "^VALID file/$h .*schema 0, validateAsset 0, checkVolumes 0" || { echo "STOP proof $h"; exit 1; }
  echo "== silhouette $h"; gate 1500 "$HERE/measure-asset-file.ts" "$C" | cut -c1-300 | tee /dev/stderr | grep -q "FAIL\|rror" && { echo "STOP silhouette $h"; exit 1; }
  echo "== publish $h"; (cd "$H" && gate 1200 publish.ts "$h" | tail -3 | cut -c1-300) | tee /dev/stderr | grep -q "^published $h" || { echo "STOP publish $h"; exit 1; }
  echo "== check $h"; gate 1500 "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$h" | cut -c1-300 | tee /dev/stderr | grep -q "✓ $h (1/1)" || { echo "STOP check $h"; exit 1; }
  echo "== catalog silhouette $h"; gate 1500 "$M" "$h" | cut -c1-300 | tee /dev/stderr | grep -q "FAIL\|rror" && { echo "STOP catalog silhouette $h"; exit 1; }
  cmp -s "$C" "$S/🗂️catalog/🏠️houses/$h/🔣️.json" || { echo "STOP $h: published file differs from the candidate"; exit 1; }
  echo "DONE $h $(sha "$C")"
done
