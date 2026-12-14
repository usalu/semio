#!/bin/zsh
# 🩺️ The check CLI of the brief for each named asset under the capacity gate: check.sh <id>… prints the lines of the CLI (`✓` is clean).
source "${0:A:h}/env.sh"
for a in "$@"; do (cd "$R" && repo capacity run --memory=1500 --language=en -- repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$a" 2>&1 | grep -v '^Run 2026\|^\[capacity\]' | cut -c1-900); done
