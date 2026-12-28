#!/bin/sh
# Renders the candidate for a critique round, one process at a time through the shared slots: `views.sh model [scale]` (eight sides, cut, from below), `views.sh plans [scale] [language]`, `views.sh sheets [scale]` (sections and elevations), `views.sh check` (fast validator).
H=$(cd "$(dirname "$0")" && pwd)
K=$(cd "$H/../.." && pwd)
P="$K/perfection"
T="$K/../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
C="$H/🔣️.json"
S=${2:-50}
N=street-court-house
case "$1" in
  model)
    cd "$T" || exit 1
    for turn in 0 45 90 135 180 225 270 315; do sh "$P/run.sh" "$BUN" r3-sheet.ts --file "$C" --scale "$S" --no-rig --no-labels --only three-quarter --turn $turn --tilt 25 | tail -1; done
    sh "$P/run.sh" "$BUN" r3-sheet.ts --file "$C" --scale "$S" --no-rig --no-labels --only three-quarter --turn 40 --tilt -20 | tail -1
    sh "$P/run.sh" "$BUN" r3-sheet.ts --file "$C" --scale "$S" --no-rig --no-labels --cut | tail -1
    sh "$P/run.sh" "$BUN" r3-sheet.ts --file "$C" --scale "$S" --no-rig --no-labels | tail -1 ;;
  plans)
    cd "$P" && HOUSE=street-court-house DRAW_LANGUAGE=${3:-en} sh run.sh "$BUN" draw.ts "$S" set "ground-floor-plan,first-floor-plan,second-floor-plan,$([ "$S" = 500 ] && echo site-plan || echo roof-plan)" | tail -4 ;;
  sheets)
    cd "$P" && HOUSE=street-court-house DRAW_LANGUAGE=${3:-en} sh run.sh "$BUN" draw.ts "$S" set section-a,section-b,section-c,east-elevation,west-elevation,north-elevation,south-elevation | tail -7 ;;
  check)
    cd "$T" && sh "$P/run.sh" "$BUN" r3-validate.ts --file "$C" --no-print > "$P/🗑️generated/$N.check.txt" 2>&1; cut -c1-500 "$P/🗑️generated/$N.check.txt" | awk '{k=$1" "$2; c[k]++; if (c[k]<=4) print} END {for (k in c) if (c[k]>4) print "  ("c[k]" x "k")"}' ;;
  sheet)
    G="$P/🗑️generated/$N"; V="${4:-light-solid}"; cd "$P" && HOUSE=$N DRAW_LANGUAGE=${3:-en} sh run.sh "$BUN" draw.ts "$S" set "ground-floor-plan,first-floor-plan,second-floor-plan,$([ "$S" = 500 ] && echo site-plan || echo roof-plan),section-a$([ "$S" = 500 ] || echo ,section-b,section-c),east-elevation,west-elevation,north-elevation,south-elevation" "$V" > /dev/null
    sh run.sh "$BUN" contact.ts "$G/plans.$S.png" 2 "$G"/$N.s$S.*-plan.$V.png > /dev/null; sh run.sh "$BUN" contact.ts "$G/cuts.$S.png" 2 "$G"/$N.s$S.section-*.$V.png "$G"/$N.s$S.*-elevation.$V.png > /dev/null; ls "$G"/plans.$S.png "$G"/cuts.$S.png ;;
  three)
    cd "$T" || exit 1; O="$T/🗑️generated/r3-sheet/file"; G="$P/🗑️generated/$N"
    for turn in 0 45 90 135 180 225 270 315; do sh "$P/run.sh" "$BUN" r3-sheet.ts --file "$C" --scale "$S" --paint material --no-rig --no-labels --only three-quarter --turn $turn --tilt 25 > /dev/null; done
    sh "$P/run.sh" "$BUN" r3-sheet.ts --file "$C" --scale "$S" --paint material --no-rig --no-labels --only three-quarter --turn 40 --tilt -20 > /dev/null
    sh "$P/run.sh" "$BUN" r3-sheet.ts --file "$C" --scale "$S" --paint material --no-rig --no-labels --cut > /dev/null
    ls -t "$O" | grep "$N.s$S" | head -12; cd "$P" && sh run.sh "$BUN" contact.ts "$G/three.$S.png" 3 $(ls -t "$O"/$N.s$S.*three-quarter*.png | head -9) > /dev/null; ls "$G/three.$S.png" ;;
esac
