#!/bin/zsh
# 🔏️ capture-in-copy.sh <stage> [<copy>]: asks the eight entries a strict capture starts from (`repo run`, `affected`, `run-many`, the readiness step `repo-mcp`) whether they still reach a test runner, in a whole copy with the stage laid over live (turn-7 after a type check). Refuses when the copy does not hold exactly the stage's texts. Exit 0: all eight clean.
# @see ../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/capture-reaches-no-test-runner.ts by lean-builds
T=${0:A:h}; V=${1%-stage}-stage; M=${2:-$HOME/.local/share/semio/bounded-mirrors/turn-7}; S=$HOME/.local/share/semio/$V/tree; L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'; BUN=$HOME/.local/bin/bun; X=$T:h/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/capture-reaches-no-test-runner.ts
(cd $S && find . -type f) | while read f; do cmp -s $S/$f $M/$f || { echo "THE COPY DOES NOT HOLD THE STAGE: $f"; exit 3; }; done || exit 3
E="$L/⚡️caching/🚀️bootstrap/🛠️tools"; cd $M || exit 3
entries=($L/🏗️build/🕸️graph/🟦️.ts $L/🏗️build/🕸️graph/🕰️generations/🔌️load/🟨️.mjs $L/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🟨️.mjs $L/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts $L/🏗️build/📸️snapshot/🧊️frozen/📋️used/🟦️.ts $E/🔏️authorizers/📦️runtime/🟦️.ts $E/🔏️authorizers/📜️script.ts $L/⚡️caching/🦀️cargo/📦️units/🏗️compiler/📥️entry/📜️script.ts)
for e in $entries; do [ -f $e ] || { echo "no such entry: $e"; exit 3; }; done
echo "$(date +%T) ${#entries} entries in $M"; [ ${#entries} -ge 8 ] || { echo "fewer than eight entries found"; exit 3; }
exec env BUN_JSC_forceRAMSize=536870912 MIMALLOC_PURGE_DELAY=0 nice -n 19 $BUN $X $entries
