#!/bin/zsh
# 🚦️ Runs one TypeScript tool of this folder (or an absolute path) under the capacity gate with the pinned bun: q.sh <megabytes> <tool.ts> <args…>
source "${0:A:h}/env.sh"
mb="$1"; t="$2"; shift 2; [[ "$t" == /* ]] || t="$P/$t"
cd "$R" && repo capacity run --memory="$mb" --cpu=1 --language=en -- zsh "$A/run.sh" "$t" "$@" 2>&1 | grep -v '^Run 2026\|^\[capacity\]\|^Queued'
