#!/bin/sh
# 🧾️ Regenerates the candidate and proves it: sh prove-garden-veranda-house.sh [fast|full|gates]; logs in the PNG folder of the house.
K="$(cd "$(dirname "$0")/../.." && pwd)"; P="$K/perfection"; G="$P/🗑️generated/garden-veranda-house"; R="$K/../../../../../../.."
T="$K/../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
S="$R/🎓️teaching/🏛️architecture/🧍️staffage"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); C="$K/assets/garden-veranda-house/🔣️.json"; mkdir -p "$G"
if [ "$1" != "gates" ]; then
  sh "$P/run.sh" python3 "$K/assets/garden-veranda-house/author-garden-veranda-house.py" > "$G/author.log" 2>&1 || { tail -5 "$G/author.log"; exit 1; }
  cd "$T" && sh "$P/run.sh" "$BUN" r3-validate.ts --file "$C" --no-print > "$G/fast.log" 2>&1; cut -c1-700 "$G/fast.log" | head -40
fi
if [ "$1" = "full" ]; then cd "$T" && sh "$P/run.sh" "$BUN" r3-validate.ts --file "$C" --volumes > "$G/full.log" 2>&1; cut -c1-900 "$G/full.log" | tail -40; fi
if [ "$1" = "full" ] || [ "$1" = "gates" ]; then
  cd "$T" && sh "$P/run.sh" "$BUN" "$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️fable-houses/measure-asset-file.ts" "$C" > "$G/gate.log" 2>&1; cut -c1-500 "$G/gate.log" | tail -12
  sh "$P/run.sh" "$BUN" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$C" > "$G/check.log" 2>&1; cut -c1-500 "$G/check.log" | tail -12
fi
