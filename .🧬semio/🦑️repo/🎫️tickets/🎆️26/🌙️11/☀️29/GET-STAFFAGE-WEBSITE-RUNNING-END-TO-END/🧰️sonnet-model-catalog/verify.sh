#!/bin/zsh
# usage: verify.sh  model-split case, quick scenario, then the type check of library, react and site (one capacity grant each); results in the generated folder (verify.out)
D="${0:A:h}"; T="${D:h}"; G="$T/🗑️generated/sonnet-model-catalog"
cd /Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage || exit 1
repo test-file 🌐️site/🧪️tests/🧊️model-split/🥒️.feature 2>&1 | grep -E "^(passed|FAILED|failed)|^test-file:|^  error" | cut -c1-300 > "$G/verify.out"
"$D/run.sh" 800 quick.ts 2>&1 | grep -E "quick\]" >> "$G/verify.out"
for p in library react site; do repo capacity run --memory=2000 --cpu=1 -- /bin/sh "$T/🧰️sonnet-tone-fill/tsc.sh" $p 2>&1 | grep -E "exit [0-9]+ errors" >> "$G/verify.out"; done
echo done >> "$G/verify.out"
