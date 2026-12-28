#!/bin/sh
# 🎥 Renders the candidate in 3D from eight sides, from above, from below and cut, and joins them to contact sheets: `views-courtyard-pool-house.sh [scale]`.
cd "$(dirname "$0")" || exit 1
HERE=$(pwd); P="$HERE/../../perfection"; OUT="$P/🗑️generated/courtyard-pool-house"; S=${1:-50}
T="$HERE/../../../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); R="sh $P/run.sh $BUN"; F="$T/🗑️generated/r3-sheet/file/courtyard-pool-house.s$S.body.three-quarter"
mkdir -p "$OUT"; cd "$T" || exit 1
shot() { $R r3-sheet.ts --file "$HERE/🔣️.json" --scale "$S" --no-rig --no-labels --only three-quarter --turn "$1" --tilt "$2" --paint material $3 >/dev/null 2>&1; }
for t in 0 45 90 135 180 225 270 315; do shot $t 28; done
shot 45 70; shot 225 70; shot 45 -20; shot 225 -20; shot 45 28 --cut; shot 225 28 --cut
ls "$T/🗑️generated/r3-sheet/file/" | grep "courtyard-pool-house.s$S" | grep cut
cd "$P" || exit 1
$R contact.ts "$OUT/3d-$S-a.png" 2 "$F.turn0-tilt28.no-rig.no-labels.material.png" "$F.turn45-tilt28.no-rig.no-labels.material.png" "$F.turn90-tilt28.no-rig.no-labels.material.png" "$F.turn135-tilt28.no-rig.no-labels.material.png"
$R contact.ts "$OUT/3d-$S-b.png" 2 "$F.turn180-tilt28.no-rig.no-labels.material.png" "$F.turn225-tilt28.no-rig.no-labels.material.png" "$F.turn270-tilt28.no-rig.no-labels.material.png" "$F.turn315-tilt28.no-rig.no-labels.material.png"
G="$T/🗑️generated/r3-sheet/file/courtyard-pool-house.s$S.body.three-quarter.cut"
$R contact.ts "$OUT/3d-$S-d.png" 1 "$G.turn45-tilt28.no-rig.no-labels.material.png" "$G.turn225-tilt28.no-rig.no-labels.material.png"
$R contact.ts "$OUT/3d-$S-c.png" 2 "$F.turn45-tilt70.no-rig.no-labels.material.png" "$F.turn225-tilt70.no-rig.no-labels.material.png" "$F.turn45-tilt-20.no-rig.no-labels.material.png" "$F.turn225-tilt-20.no-rig.no-labels.material.png"
