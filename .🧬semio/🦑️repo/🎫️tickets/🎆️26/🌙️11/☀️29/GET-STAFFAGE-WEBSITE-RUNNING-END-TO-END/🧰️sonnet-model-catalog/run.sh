#!/bin/zsh
# usage: run.sh <memory-mb> <tool.ts> <args…>  one tool of this folder under a capacity grant, with the pinned bun in the TypeScript package of staffage
D="${0:A:h}"
R=/Users/ueli/Documents/semio
B=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
S="$R/🎓️teaching/🏛️architecture/🧍️staffage"
m="$1"; t="$2"; [[ "$t" == /* ]] || t="$D/$t"
cd "$S/📦️packages/🟦️typescript" && repo capacity run --memory="$m" --cpu=1 -- "$B" "$t" "${@:3}"
