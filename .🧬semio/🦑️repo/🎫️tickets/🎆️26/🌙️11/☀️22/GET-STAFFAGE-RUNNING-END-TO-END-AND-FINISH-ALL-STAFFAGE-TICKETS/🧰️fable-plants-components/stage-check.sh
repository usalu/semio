#!/usr/bin/env bash
# Usage: stage-check.sh <catalog root> <asset id>...   the check CLI of each asset inside a catalog root, the staged catalog of stage.sh or the live catalog (LABEL names the output folder, default stage) (`--catalog <stage root> --asset <id> --volumes`), the assets one after the other under one capacity request (MEMORY in MB, default 1500); output 🗑️generated/fable-plants-components/<label>/<id>.check.txt, one line per asset in <label>/summary.txt
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; T="$(cd "$HERE/.." && pwd)"; ROOT="$(cd "$T/../../../../../../.." && pwd)"
S="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage"; BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"; O="$T/🗑️generated/fable-plants-components/${LABEL:-stage}"; mkdir -p "$O"
stage="$1"; shift
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-1500}" --language=en -- "$0" "$stage" "$@"; fi
for id in "$@"; do started=$(date +%s)
(cd "$S" && timeout 3000 "$BUN" 🔨️modules/🗂️catalog/🩺️check/🟦️.ts --catalog "$stage" --asset "$id" --volumes) > "$O/$id.check.txt" 2>&1
echo "$id check $? ($(grep -c '✓' "$O/$id.check.txt") ✓ $(grep -c '✗' "$O/$id.check.txt") ✗) seconds $(( $(date +%s) - started )) $(shasum -a 256 "$stage"/*/"$id"/🔣️.json | cut -c1-16)" | tee -a "$O/summary.txt"
done
