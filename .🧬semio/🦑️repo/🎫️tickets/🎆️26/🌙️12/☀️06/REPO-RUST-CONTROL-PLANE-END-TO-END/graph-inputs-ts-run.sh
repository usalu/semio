#!/bin/zsh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END"
R=${REPO_BIN:-/private/tmp/claude-501/s/488466868768/scratchpad/t/debug/repo}
OUT=$1; ROOTFILE=$2
ROOTS=("${(@f)$(cat $ROOTFILE)}")
$R tools exec --light bun -- "$PWD/$T/graph-inputs-ts-dump.mjs" "$PWD" "$PWD/$OUT" late "${ROOTS[@]}"
