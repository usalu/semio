#!/bin/sh
# 🏁️ Last chain of a step: print validation (repeated while the host ends it), publish, the five style kits, the style check, then the full proof; logs in the PNG folder: sh finish-twin-cantilever-house.sh
A="$(cd "$(dirname "$0")" && pwd)"; K="$(dirname "$(dirname "$A")")"; H=twin-cantilever-house; L="$K/perfection/🗑️generated/$H"
T2="$K/../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"; BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); RUN="sh $K/perfection/run.sh"
: > "$L/finish.log"
n=0; until grep -q "VALID file" "$L/print.log" 2>/dev/null || [ $n -ge 5 ]; do n=$((n+1)); sh "$A/check-$H.sh" print > "$L/print.log" 2>&1; done
grep "VALID file\|PRINT\|ASSET" "$L/print.log" | cut -c1-300 >> "$L/finish.log"
grep -q "^VALID" "$L/print.log" || { echo STOPPED >> "$L/finish.log"; exit 0; }
(cd "$K" && $RUN "$BUN" publish.ts $H 2>&1 | tail -2 | cut -c1-200; date) >> "$L/finish.log"
for s in goofy futuristic retro aquarell; do (cd "$T2/🧰️$s" && $RUN python3 $H.py 2>&1 | tail -1 | cut -c1-200) >> "$L/finish.log"; done
(cd "$T2/🧰️manga" && $RUN python3 author.py "🏠️houses/$H" 2>&1 | tail -1 | cut -c1-200) >> "$L/finish.log"
(cd "$T2" && $RUN "$BUN" "🧰️check-styles-all.ts" --asset $H 2>&1 | tail -1 | cut -c1-200; date) >> "$L/finish.log"
echo STYLESDONE >> "$L/finish.log"
n=0; until grep -q "VALID file" "$L/full.log" 2>/dev/null || [ $n -ge 4 ]; do n=$((n+1)); sh "$A/check-$H.sh" full > "$L/full.log" 2>&1; done
grep "VALID file\|VOLUMES\|ASSET" "$L/full.log" | cut -c1-300 >> "$L/finish.log"
(sh "$A/check-$H.sh" cli 2>&1 | grep "(1/1)") >> "$L/finish.log"
echo ALLDONE >> "$L/finish.log"
