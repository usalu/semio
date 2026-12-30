#!/bin/zsh
# 🧭️ Runs browser journeys against a site folder under a browser memory grant, one browser at a time. Usage: stage-journeys.sh <run-id> <site folder> <en|de> <journey,journey,...|all>   Results: 🗑️generated/journeys/<run-id>
here=${0:A:h}; live=${here%%/.🧬semio/*}; cd "$live" || exit 2
bun=$(ls -t "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1); only=(); [ "$4" = all ] || only=(--only=$4)
/usr/bin/lockf -k "$HOME/.lp/${BROWSER_LOCK:-browser}.lock" sh "$here/granted.sh" 1500 "$bun" "$here/lowpoly-journeys.ts" --site="$2" --run-id="$1" --lang="$3" --timeout=${TIMEOUT:-180} $only 2>&1 | grep -v '^\[capacity\]\|^\[implementation\]\|^Run '
