#!/bin/zsh
# 🚦️ Runs `lab.ts` under the capacity gate: lab.sh <asset id> <clip id> [--write] [--profile <from> <to> <count>]
cd /Users/ueli/Documents/semio && repo capacity run --memory=600 --language=en -- repo tools exec bun -- "${0:A:h}/lab.ts" "$@" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Waiting\|^\[tools\]'
