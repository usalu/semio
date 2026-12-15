#!/bin/zsh
# 🔁️ Runs the check CLI again on the candidates of the given people (`landing/<id>.json`, `--file`) inside one capacity grant and rewrites `$G/proof/<id>.check.txt`: recheck.sh <id>… (for candidates whose check step crashed on a broken import of the live tree).
source "${0:A:h}/env.sh"
if [[ "${INSIDE:-}" != 1 ]]; then (cd "$R" && INSIDE=1 repo capacity run --memory=${MEMORY:-1000} --language=en -- zsh "$K/recheck.sh" "$@" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Waiting\|^\[tools\]'); exit 0; fi
for a in "$@"; do (cd "$S" && "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$K/landing/$a.json") > "$G/proof/$a.check.txt" 2>&1; echo "$a check $? $(grep -m1 '^[✓✗]' "$G/proof/$a.check.txt")"; done
