#!/bin/zsh
# 🔎️ Type-checks the page graph of a source folder with the native compiler under a memory grant of 3584 MB (measured peak 3.27 GB on the cut). Usage: stage-types.sh [<root folder>] [<report.json>]   Env: SHOW=<rows printed>
here=${0:A:h}; root=${1:-$HOME/.lp/stage}
bun=$(ls -t "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$here/../../../../../../.." && sh "$here/granted.sh" 3584 "$bun" "$here/stage-types.ts" "$root" ${2:+"$2"}
