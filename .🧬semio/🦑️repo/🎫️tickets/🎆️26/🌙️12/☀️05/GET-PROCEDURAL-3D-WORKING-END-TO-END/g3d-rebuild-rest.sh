#!/bin/sh
# 🧊 Rebuilds brep then generation3d (component, session, prepare, activate), each under an admitted capacity grant; flow and math are already fresh.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END"
M="✏️s/🔌️plugins/🌊️flow/🧩️extensions"
repo capacity run --memory="${G3D_GRANT_MB:-3000}" -- sh "$T/g3d-comps.sh" "brep:$M/📐️brep/🧩️component/📦️packages/🦀️rust" || exit $?
repo capacity run --memory="${G3D_GRANT_MB:-3000}" -- sh "$T/g3d-chain.sh" component
