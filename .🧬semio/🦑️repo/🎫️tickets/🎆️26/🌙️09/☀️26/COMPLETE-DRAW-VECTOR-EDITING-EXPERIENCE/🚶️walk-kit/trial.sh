#!/bin/zsh
# usage: trial.sh <port> <step…> — the trial page's walk in the coordinator's order, one browser at a time, each step through the capacity gate.
# steps: open quick frame lasso made dblclick keys colour thick pictures memory basics
kit="${0:A:h}"
port=$1; shift
out="$kit/../🗑️generated/trial"
mkdir -p "$out"
cd /Users/ueli/Documents/semio
export ORIGIN="http://localhost:$port" SEMIO_RELEASE_SOURCE="${SEMIO_RELEASE_SOURCE:-/Users/ueli/Documents/semio}"
probe() {
  local name=$1 script=$2; shift 2
  env "$@" DEADLINE=${DEADLINE:-1500} repo capacity run --memory=1536 -- zsh "$kit/run-direct.sh" trial-$name probe --probe "$kit/probes/$script.mjs" --bare --locale en --out "$out/$name" > "$out/$name.log" 2>&1
  print "== $name exit $?"
  grep -E "^\[(atonce|quick|marquee|lasso|made|dblclick|keys|colour|long|wave|drop|paste|picker)|FAIL|STOPPED" "$out/$name.log" | cut -c1-260
}
for step in "$@"; do
  case $step in
    open) probe open atonce WAY=key WALK_SETTLE_MS=0 ;;
    quick) probe quick quick ;;
    frame) probe frame marquee ;;
    lasso) probe lasso lasso2 ;;
    made) probe made made-selection ;;
    dblclick) probe dblclick double-click ;;
    keys) probe keys tool-keys ;;
    colour) probe colour colour-live ;;
    thick) probe thick outline SECONDS_DRAWN=20 THICK=1 NOUNDO=1 ;;
    pictures) probe pictures image-import CASES=small,bigpng,bigjpg WAYS=picker,drop,paste ;;
    memory) probe memory strokes WALK_SW=block TARGETS=100,250 ;;
    basics) zsh "$kit/basics-until.sh" $(( $(date +%s) + ${MINUTES:-90} * 60 )) "$out/basics" en tool file key operation context layers field command pointer
            python3 -I -B "$kit/basics-table.py" "$out/basics" "the trial page (port $port)" "🚶️basics-results-trial.md" ;;
  esac
done
