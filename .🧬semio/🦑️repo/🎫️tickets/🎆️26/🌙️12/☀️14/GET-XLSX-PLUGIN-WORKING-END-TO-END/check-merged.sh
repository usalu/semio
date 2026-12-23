#!/bin/zsh
# 🔎️ Native keep-going check of the merged stage features-large with its own build folder. Usage: check-merged.sh   Env: LINES_MAX=170
T=${0:A:h}; P=/private/tmp/claude-501/s/120007659144/scratchpad
export PACKAGES=xlsx-packages-next.txt OWN=xlsx-merged JOBS=${JOBS:-3} LINES_MAX=${LINES_MAX:-170} CARGO_PROFILE_DEV_DEBUG=0
"$T/check-native.sh" $P/features-large /Users/ueli/.l/3f08/xlsx-next merged; code=$?
L="$T/🗑️generated/laws-merged.log"; echo "units $(grep -cE '^ +(Compiling|Checking)' "$L")"; grep -E '^error: could not compile' "$L" | sort | uniq -c | cut -c1-160
exit $code
