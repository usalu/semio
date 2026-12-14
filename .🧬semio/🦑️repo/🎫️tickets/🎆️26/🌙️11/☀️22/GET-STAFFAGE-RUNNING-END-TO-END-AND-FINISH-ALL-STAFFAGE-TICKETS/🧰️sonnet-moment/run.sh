#!/bin/zsh
# 🧪️ Runs the moment tools under one capacity grant of 1200 MB: run.sh <mb> <tool args…> (a `.ts` of this folder, or `measure` for the catalog measurement of the check module); output to ../🗑️generated/sonnet-moment/<name>.txt
R=/Users/ueli/Documents/semio
L="${0:A:h}"
S="🎓️teaching/🏛️architecture/🧍️staffage"
cd "$R" || exit 1
mb="$1"; shift
if [[ "$1" == measure ]]; then
  shift
  repo capacity run --memory="$mb" --language=en -- repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts" "$@" 2>&1 | grep -v '^Run 2026\|^\[capacity\]\|^\[tools\]\|^Waiting\|^Queued'
else
  tool="$1"; shift
  repo capacity run --memory="$mb" --language=en -- repo tools exec bun -- "$L/$tool" "$@" 2>&1 | grep -v '^Run 2026\|^\[capacity\]\|^\[tools\]\|^Waiting\|^Queued'
fi
