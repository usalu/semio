#!/bin/sh
# 🏠️ Lane fable-houses-manga, the inside of one capacity grant: refreshes the rig facts of the houses in EVAL_SLUGS (`eval.ts`, comma list), then authors each house of the `+` list and checks and previews it with `house-look.ts`,
# one bun process per scale and per cell group (CELLS, default: validators only, each drawing alone, then the two axonometrics), every process under a watchdog that ends its own tree above LIMIT MB (default 1250) and prints the peak.
# Usage (through house-run.sh): sh house-job.sh <slug>[+<slug>…] <scale>[,<scale>…] [house-look.ts options]; or `--batch <file>`: every line of the file is one such call with its own settings, e.g. `CATALOG=1 CELLS="none plan" sh house-job.sh a 100,200`, run one after the other in the same grant. LOGS=1 writes the output of a call to 🗑️generated/manga/chain-<houses>.log as it runs. MOVES=<scale> adds one pose and one clip frame at that scale; a call that covers 1:50, 1:200 and 1:500 ends with the contact sheet of `house-sheet.py`. With CATALOG=1 the draft is validated first and only a clean one is written to the catalog; then and the two canonical checks of the roll-out ticket run on it.
HERE="$(cd "$(dirname "$0")" && pwd)"
if [ "$1" = "--batch" ]; then
  while IFS= read -r LINE; do
    [ -n "$LINE" ] && eval "env $LINE"
  done < "$2"
  exit 0
fi
HOUSES="$1"; SCALES="$2"; shift 2
[ -n "$LOGS" ] && exec > "$HERE/../🗑️generated/manga/chain-$HOUSES.log" 2>&1
DRAFT="$HERE/../🗑️generated/manga/house-draft"
LIMIT="${LIMIT:-1250}"
tree() {
  for C in $(pgrep -P "$1"); do tree "$C"; done
  echo "$1"
}
guarded() {
  "$@" &
  PID=$!
  PEAK=0
  while kill -0 "$PID" 2>/dev/null; do
    NOW=$(ps -o rss= -p "$(tree "$PID" | paste -sd, -)" 2>/dev/null | awk '{s+=$1} END {printf "%d", s/1024}')
    [ "${NOW:-0}" -gt "$PEAK" ] && PEAK="$NOW"
    if [ "${NOW:-0}" -gt "$LIMIT" ]; then
      echo "   WATCHDOG: tree of $PID at $NOW MB above $LIMIT MB, ended"
      kill $(tree "$PID") 2>/dev/null
      break
    fi
    sleep 1
  done
  wait "$PID" 2>/dev/null
  echo "   peak resident memory of the process tree: $PEAK MB"
}
if [ -n "$EVAL_SLUGS" ]; then
  for S in $(echo "$EVAL_SLUGS" | tr ',' ' '); do
    guarded repo tools exec --light bun -- "$HERE/eval.ts" "🏠️houses/$S" >/dev/null || exit 1
  done
fi
for SLUG in $(echo "$HOUSES" | tr '+' ' '); do
  if [ "$CATALOG" = "1" ]; then
    python3 "$HERE/author.py" --draft "$DRAFT" "🏠️houses/$SLUG" || continue
    GATE="$(guarded repo tools exec --light bun -- "$HERE/house-look.ts" --asset "🏠️houses/$SLUG" --rendition "$DRAFT/$SLUG.json" --scales "$(echo "$SCALES" | cut -d, -f1)" --png none 2>&1)"
    if ! echo "$GATE" | grep -q "schema ok; issues 0"; then
      echo "-- $SLUG NOT PUBLISHED, the draft has issues:"; echo "$GATE" | head -12 | cut -c1-400; continue
    fi
    python3 "$HERE/author.py" "🏠️houses/$SLUG" || continue
    SOURCE=""
    T2="$HERE/.."
    echo "-- $SLUG canonical checks (check-styles-all, check-volumes)"
    guarded repo tools exec --light bun -- "$T2/🧰️check-styles-all.ts" --style manga --asset "$SLUG" 2>&1 | tail -6 | cut -c1-600
    guarded repo tools exec --light bun -- "$T2/🧰️check-volumes.ts" --style manga --asset "$SLUG" --issues-only true 2>&1 | tail -6 | cut -c1-600
  else
    python3 "$HERE/author.py" --draft "$DRAFT" "🏠️houses/$SLUG" || continue
    SOURCE="--rendition $DRAFT/$SLUG.json"
  fi
  for SCALE in $(echo "$SCALES" | tr ',' ' '); do
    if [ -n "$CELLS" ]; then SETS="$CELLS"; else SETS="none elevation front plan front-left,back-right"; fi
    for GROUP in $SETS; do
      echo "-- $SLUG 1:$SCALE cells $GROUP"
      if [ "$GROUP" = "none" ]; then
        guarded repo tools exec --light bun -- "$HERE/house-look.ts" --asset "🏠️houses/$SLUG" $SOURCE --scales "$SCALE" --png none "$@"
      else
        rm -f "$HERE/../🗑️generated/manga/houses/$SLUG-$SCALE-"[23]"d-$(echo "$GROUP" | tr ',' '+').png"
        guarded repo tools exec --light bun -- "$HERE/house-look.ts" --asset "🏠️houses/$SLUG" $SOURCE --scales "$SCALE" --cells "$GROUP" "$@" | grep -v "^   [a-z-]* [a-z]*\.[a-z]*: \|^== \|^1:"
      fi
    done
  done
  case "$SCALES" in *50*200*500*) echo "-- $SLUG contact sheet"; guarded python3 "$HERE/house-sheet.py" "$SLUG";; esac
  if [ -n "$MOVES" ]; then
    POSE="$(python3 -c "import json,sys;d=json.load(open(sys.argv[1]));print(([p for p in d['poses'] if p in ('glazing-open','doors-open')]+d['poses'][-1:])[0])" "$HERE/../🗑️generated/manga/eval/$SLUG.json")"
    CLIP="$(python3 -c "import json,sys;d=json.load(open(sys.argv[1]));print(([c for c in d['clips'] if c in ('swing','doors-open')]+d['clips'][:1])[0])" "$HERE/../🗑️generated/manga/eval/$SLUG.json")"
    echo "-- $SLUG 1:$MOVES pose $POSE and clip $CLIP at 0.5 s"
    guarded repo tools exec --light bun -- "$HERE/house-look.ts" --asset "🏠️houses/$SLUG" $SOURCE --scales "$MOVES" --pose "$POSE" --cells front-left "$@" | grep -v "^   [a-z-]* [a-z]*\.[a-z]*: \|^1:"
    guarded repo tools exec --light bun -- "$HERE/house-look.ts" --asset "🏠️houses/$SLUG" $SOURCE --scales "$MOVES" --clip "$CLIP" --t 0.5 --cells elevation "$@" | grep -v "^   [a-z-]* [a-z]*\.[a-z]*: \|^1:"
  fi
done
