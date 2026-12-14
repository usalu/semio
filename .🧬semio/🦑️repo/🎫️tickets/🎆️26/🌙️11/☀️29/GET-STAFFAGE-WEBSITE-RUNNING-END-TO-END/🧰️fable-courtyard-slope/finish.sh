#!/bin/sh
# 🏁 Proof, check CLI, publish and renders of both houses, one step after the other; stops before publishing when a proof or check fails. Run under `repo capacity run`; logs go to the folder given as first argument.
G="$1"
BUN="/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
H="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
P="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
CHECK="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts"
ok=0
for s in courtyard-pool-house slope-cantilever-house; do
  (cd "$P" && "$BUN" r3-validate.ts --file "$H/assets/$s/🔣️.json" --volumes) > "$G/proof-$s.log" 2>&1; r=$?; echo "exit $r" >> "$G/proof-$s.log"; [ $r -eq 0 ] || ok=1
  "$BUN" "$CHECK" --file "$H/assets/$s/🔣️.json" > "$G/check-$s.log" 2>&1; r=$?; echo "exit $r" >> "$G/check-$s.log"; [ $r -eq 0 ] || ok=1
done
echo "proofs and checks: $ok" > "$G/finish.log"
[ $ok -eq 0 ] || exit 1
for s in courtyard-pool-house slope-cantilever-house; do
  (cd "$H" && "$BUN" publish.ts $s) > "$G/publish-$s.log" 2>&1; r=$?; echo "exit $r" >> "$G/publish-$s.log"; [ $r -eq 0 ] || ok=1
done
echo "publish: $ok" >> "$G/finish.log"
{
cd "$H/assets/courtyard-pool-house"
R=render-courtyard-pool-house.ts
O="🗑️generated/2d"
for L in en de; do
  for S in 50 100 200; do
    DRAWING_LANGUAGE=$L "$BUN" $R $S grid section-a,section-d,elevation-west,elevation-east && mv "$O/s$S.set-1.$L.png" "$O/s$S.walls.$L.png"
    DRAWING_LANGUAGE=$L "$BUN" $R $S grid ground-floor-plan,elevation-south,elevation-north,section-c
  done
  DRAWING_LANGUAGE=$L "$BUN" $R 500 set ground-floor-plan,elevation-south,section-a,elevation-west,elevation-east
done
"$BUN" $R 100 views light-line
"$BUN" $R 100 views light-line glazing-open
"$BUN" $R 500 views light-line
"$BUN" $R 500 views light-line glazing-open
cd "$H/assets/slope-cantilever-house"
for L in en de; do
  for S in 50 100 200; do "$BUN" draw-slope-cantilever-house.ts $S grid west-elevation,east-elevation,section-a,upper-floor-plan light-line $L; done
  "$BUN" draw-slope-cantilever-house.ts 500 set west-elevation,east-elevation,section-a light-line $L
done
"$BUN" draw-slope-cantilever-house.ts 100 views light-line
"$BUN" draw-slope-cantilever-house.ts 500 views light-line
} > "$G/render.log" 2>&1
echo "render: $?" >> "$G/finish.log"
exit $ok
