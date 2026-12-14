#!/bin/zsh
# 🚦️ Runs one tool of this folder with bun under the capacity gate: run.sh <megabytes> <tool.ts> <args…>
mb="$1"; t="$2"; shift 2
cd /Users/ueli/Documents/semio && repo capacity run --memory="$mb" --language=en -- repo tools exec bun -- "${0:A:h}/$t" "$@" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Waiting\|^\[tools\]'
