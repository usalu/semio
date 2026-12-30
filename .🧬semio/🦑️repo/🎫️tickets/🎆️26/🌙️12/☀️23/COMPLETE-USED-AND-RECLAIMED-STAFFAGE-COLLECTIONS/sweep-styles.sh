#!/bin/zsh
# 🕳️ Lowest points of the five renditions of the assets given as arguments (10 mm limit), one after another: result in `🗑️generated/sweep/styles.txt`.
cd "${0:A:h}"; BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); mkdir -p 🗑️generated/sweep; touch 🗑️generated/sweep/styles.txt
for s in "$@"; do for t in goofy aquarell manga futuristic retro; do $BUN ground.ts $s --style $t --limit 0.01 2>&1 | tail -1 >> 🗑️generated/sweep/styles.txt; done; done; echo SWEEPDONE >> 🗑️generated/sweep/styles.txt
