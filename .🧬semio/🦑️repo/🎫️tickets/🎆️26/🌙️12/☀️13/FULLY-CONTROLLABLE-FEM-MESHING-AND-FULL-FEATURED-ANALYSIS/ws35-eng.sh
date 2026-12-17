#!/bin/bash
# usage: ws35-eng.sh <log name> <engine crate dir> <cargo args...>   (lane m8, release)
T0="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS"
mkdir -p "$T0/🗑️generated/ws35"
out="$1"; shift
"$T0/ws35-cargo.sh" "$T0/🗑️generated/ws35/$out.txt" "$@"
