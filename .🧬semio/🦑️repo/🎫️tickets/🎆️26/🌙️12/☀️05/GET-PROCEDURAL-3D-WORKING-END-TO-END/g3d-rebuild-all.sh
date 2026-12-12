#!/bin/sh
# 🧊 Rebuilds flow, math, brep and generation3d one at a time, each under an admitted capacity grant (the host warden cancels unadmitted heavy drivers), then prepares and activates; status in generated/g3d-comps.status.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END"
M="✏️s/🔌️plugins/🌊️flow/🧩️extensions"
for row in "flow:🌎️hub/🧩️compositions/🌊️flow/🧩️component/📦️packages/🦀️rust" "math:$M/🧮️math/🧩️component/📦️packages/🦀️rust" "brep:$M/📐️brep/🧩️component/📦️packages/🦀️rust"; do
  repo capacity run --memory="${G3D_GRANT_MB:-3000}" -- sh "$T/g3d-comps.sh" "$row" || exit $?
done
repo capacity run --memory="${G3D_GRANT_MB:-3000}" -- sh "$T/g3d-chain.sh" component
