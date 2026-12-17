#!/bin/sh
# 🌊 Rebuilds the flow component, then generation3d (component, session, prepare, activate), each under its own capacity grant; math and brep are unaffected by flow-host edits.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END"
repo capacity run --memory="${G3D_GRANT_MB:-3000}" -- sh "$T/g3d-comps.sh" "flow:🌎️hub/🧩️compositions/🌊️flow/🧩️component/📦️packages/🦀️rust" || exit $?
repo capacity run --memory="${G3D_GRANT_MB:-3000}" -- sh "$T/g3d-chain.sh" component
