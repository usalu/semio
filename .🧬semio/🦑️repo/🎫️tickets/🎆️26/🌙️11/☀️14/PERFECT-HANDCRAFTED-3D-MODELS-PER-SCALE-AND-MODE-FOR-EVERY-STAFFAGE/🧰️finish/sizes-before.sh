#!/bin/zsh
# 📏️ The sizes before any cure, inside the grant of its caller, into `$GEN/<label>/`: the SVG of every pose of `sectional-garage-door`, the SVG of the default pose of the four assets with traced drawings, and the GLB of every pose of `weeping-willow` and the thin-margin trees. sizes-before.sh [label]
source "${0:A:h}/env.sh"
d="$GEN/${1:-before}"; mkdir -p "$d"
zsh "$F/run.sh" svg-sizes.ts --poses all sectional-garage-door > "$d/svg-sectional-garage-door.txt" 2>&1
for a in dairy-cow horse scots-pine english-oak; do timeout 1500 zsh "$F/run.sh" svg-sizes.ts "$a" > "$d/svg-$a.txt" 2>&1; done
for a in weeping-willow lombardy-poplar european-beech; do timeout 900 zsh "$U/🧰️matrix/CL-T6/run.sh" "$U/🧰️matrix/CL-T6/sizes.ts" "$a" > "$d/glb-$a.txt" 2>&1; done
grep -h "SVGMAX\|SIZES" "$d"/*.txt > "$d/summary.txt"
