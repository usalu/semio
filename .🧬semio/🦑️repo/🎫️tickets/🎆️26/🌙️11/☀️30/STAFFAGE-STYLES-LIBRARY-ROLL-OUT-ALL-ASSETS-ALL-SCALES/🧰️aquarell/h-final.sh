#!/bin/sh
# 🏁 One heavy job that takes house sheets through acceptance after a change: the sheet rebuilt, check and looks of the scales given (h-job.sh), schema, pose and clip at 1:200 (h-moves.sh) and the review sheet (h-review.ts), house after house. Run under one grant: repo capacity run --memory=1350 --cpu=1 -- sh h-final.sh "<scales>" <slug> …
cd "$(dirname "$0")" || exit 1
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
scales=$1; shift
for slug in "$@"; do
  python3 "$slug.py" 2>&1 | grep -E "Error|assert|Traceback"
  sh h-job.sh "$slug" "$scales"
  sh h-moves.sh 200 "$slug"
  "$BUN" h-review.ts "$slug" 2>&1 | sed -E "s|.*/||"
done
