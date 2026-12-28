#!/bin/sh
# ✅️ Runs the author script and one check on the candidate: sh check-twin-cantilever-house.sh fast|full|cli|gate
A="$(cd "$(dirname "$0")" && pwd)"; K="$(dirname "$(dirname "$A")")"; M="$K/../.."
T="$K/../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
S="$K/../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); RUN="sh $K/perfection/run.sh"; C="$A/🔣️.json"
case "$1" in
  fast) $RUN python3 "$A/author-twin-cantilever-house.py" > /dev/null && cd "$T" && $RUN "$BUN" r3-validate.ts --file "$C" --no-print;;
  print) cd "$T" && $RUN "$BUN" r3-validate.ts --file "$C";;
  full) cd "$T" && $RUN "$BUN" r3-validate.ts --file "$C" --volumes;;
  cli) $RUN "$BUN" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$C";;
  gate) cd "$K/../../../🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️fable-houses" && $RUN "$BUN" measure-asset-file.ts "$C";;
esac
