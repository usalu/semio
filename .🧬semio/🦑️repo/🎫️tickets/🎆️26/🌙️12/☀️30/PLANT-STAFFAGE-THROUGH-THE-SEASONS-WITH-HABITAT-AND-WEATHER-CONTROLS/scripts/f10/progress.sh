#!/bin/bash
# 🎞️ progress.sh <asset> <name> <tile>…: chosen moments of one plant on one sheet (T/🗑️generated/f10/<name>.png), in a proof slot and only while memory is calm, like proof.sh. Tiles: stage[@progress][:viewpoint][:scale][:style][:snow|drought|frost]; all tiles share one frame so that growth can be compared.
T="$(cd "$(dirname "$0")/../.." && pwd)"; root=/private/tmp/claude-501/s/257783524748/scratchpad/proof-slots; mkdir -p "$root" "$T/🗑️generated/f10"
asset="$1"; name="$2"; shift 2
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); cd /Users/ueli/Documents/semio || exit 1
while :; do
  for i in 1 2 3; do
    d="$root/$i"
    if mkdir "$d" 2>/dev/null; then
      echo $$ > "$d/pid"; trap 'rm -r "${d:?}"' EXIT
      for try in 1 2 3 4 5 6 7 8 9 10; do
        until [ "$(sysctl -n kern.memorystatus_vm_pressure_level)" -eq 1 ]; do sleep 3; done
        "$BUN" --smol "$T/scripts/f10/progress.ts" "$asset" "$T/🗑️generated/f10/$name.png" "$@" 2>&1 | tail -4 | cut -c1-400; code=${PIPESTATUS[0]}
        [ "$code" -ge 128 ] && { sleep 6; continue; }
        exit "$code"
      done
      exit 1
    fi
    p=$(cat "$d/pid" 2>/dev/null); [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null && rm -r "${d:?}"
  done
  sleep 2
done
