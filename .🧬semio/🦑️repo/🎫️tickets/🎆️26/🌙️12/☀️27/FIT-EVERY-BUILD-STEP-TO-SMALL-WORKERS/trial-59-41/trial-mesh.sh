#!/bin/zsh
# The mesh part of the 59/41 trial, inside the sandbox of box.sh: trial-mesh.sh
# Needs the stages healer-check-before-replace-stage and mesh-41-stage. No start program, no ssh, no service, no real key or store; no port is used.
O=${0:A:h}
BUN=($HOME/Library/Caches/semio/runtimes/bun/*/bun(N[1]))
(( $#BUN )) || { echo "no cached bun runtime (the box may not run the one in ~/.local/bin)"; exit 1 }
TRIAL_BOX=mesh TRIAL_LIMIT=${TRIAL_LIMIT:-600} exec $O/box.sh $BUN[1] $O/trial-mesh.mjs $HOME ${O:h:h:h:h:h:h:h:h}
