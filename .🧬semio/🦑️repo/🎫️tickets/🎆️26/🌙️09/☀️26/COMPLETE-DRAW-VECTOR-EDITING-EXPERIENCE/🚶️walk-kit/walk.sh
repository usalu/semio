#!/bin/zsh
# usage: walk.sh <origin> [journey…]  — draw journeys in en and de with screenshots, console errors and failed requests.
kit="${0:A:h}"
cd /Users/ueli/Documents/semio
export PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright" SEMIO_LANGUAGE=en
origin=$1; shift
(( $# )) || set -- rectangleRecolour snappingDrag keyboardOnly clipboard
out="${WALK_OUT:-$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/🗑️generated/walk}"
for locale in en de; do
  for journey in "$@"; do
    mkdir -p "$out/$locale-$journey"
    rm -f "$out/$locale-$journey/observed.jsonl"
    repo "$kit/observe.mjs" --serve "$origin" --locale $locale --output "$out/$locale-$journey" --journey $journey > "$out/$locale-$journey/run.log" 2>&1
    code=$?
    print "$locale $journey EXIT=$code observed=$(cat "$out/$locale-$journey/observed.jsonl" 2>/dev/null | wc -l | tr -d ' ')"
  done
done
