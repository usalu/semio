#!/bin/zsh
# usage: cap.sh <log name> <cargo subcommand> [args…]  (grid2d workspace in tree2 under one capacity grant)
export WFC_REPO=$HOME/.cache/semio-wfc/tree2
export NODE_PATH=/Users/ueli/Documents/semio/node_modules
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS"
mkdir -p "$T/🗑️generated/grid2d-constraints"
cd $WFC_REPO
name=$1 sub=$2; shift 2
repo capacity run --memory=${MEM:-2800} --cpu=1 -- timeout ${LIMIT:-3600} "$T/wfc-cargo.sh" "$T/🗑️generated/grid2d-constraints/$name.log" "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.toml" "$sub" --jobs 1 "$@"
echo "finished $name $(date +%T)"
