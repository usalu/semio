#!/bin/zsh
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
# 📋️ Checks the given stages one after the other with a copy of stage-types-7.sh (so that an edit does not reach a running check); one log per stage, one line per verdict in 🗑️generated/types7-verdicts.txt. A check ended for memory is tried once more with 600 MB more.
T=${0:A:h}; G="$T/🗑️generated"; R="$T/.types7-run-$$.sh"; cp "$T/stage-types-7.sh" "$R"
for s in "$@"; do for more in 0 600; do
 TYPES7_MEMORY=$((1900+more)) TYPES7_HEAP=$((1050+more)) zsh "$R" "$s" 64 > "$G/types7-$s.txt" 2>&1; code=$?
 grep -q "\[bounded\] ENDED" "$G/types7-$s.txt" || break
done; echo "$(date '+%H:%M:%S') $s exit $code: $(grep -E 'VERDICT|FAILED|ENDED' "$G/types7-$s.txt" | tail -1 | cut -c1-260)" >> "$G/types7-verdicts.txt"; done; rm -f "$R"
