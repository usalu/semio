#!/usr/bin/env bash
# Usage: land.sh   copies every landing file over its live catalog file when the live file still is the before version of landing/📜️manifest.tsv (or already the landing file); a live file that is neither is left alone and reported. One write per file, no loop.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; T="$(cd "$HERE/.." && pwd)"; ROOT="$(cd "$T/../../../../../../.." && pwd)"; C="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
tail -n +2 "$HERE/landing/📜️manifest.tsv" | while IFS=$'\t' read -r rel before _ _ _ _; do
  live="$(shasum -a 256 "$C/$rel" | cut -d' ' -f1)"; after="$(shasum -a 256 "$HERE/landing/$rel" | cut -d' ' -f1)"
  if [ "$live" = "$after" ]; then echo "already landed $rel"; elif [ "$live" = "$before" ]; then cp "$HERE/landing/$rel" "$C/$rel"; echo "landed $rel ${after:0:16}"; else echo "LEFT ALONE $rel: live ${live:0:16} is neither before ${before:0:16} nor after"; fi
done
