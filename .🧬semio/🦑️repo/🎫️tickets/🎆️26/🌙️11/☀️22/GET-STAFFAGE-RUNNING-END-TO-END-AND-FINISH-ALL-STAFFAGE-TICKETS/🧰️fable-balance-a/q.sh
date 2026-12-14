#!/bin/zsh
# 🚦️ Runs one TypeScript tool under the capacity gate with the pinned bun and without the gate's own lines: q.sh <megabytes> <tool.ts> <args…>
source "${0:A:h}/env.sh"
mb="$1"; shift
cd "$R" && repo capacity run --memory="$mb" --cpu=1 --language=en -- zsh "$A/run.sh" "$@" 2>&1 | grep -v '^Run 2026\|^\[capacity\]'
